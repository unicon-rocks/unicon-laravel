use std::panic;
use std::thread;

use laravel::context::Context;
use tokio::runtime::{Builder, Handle, RuntimeFlavor};
use tokio::task;

/// Waits for a future from synchronous code that may be running inside of an async runtime.
///
/// Templates render synchronously, but the HTTP client and storage disks are async.
pub(crate) fn wait<T, F>(future: F) -> laravel::Result<T>
where
    T: Send,
    F: Future<Output = laravel::Result<T>> + Send,
{
    match Handle::try_current() {
        // The server's runtime: its other tasks move to another thread while this one waits.
        Ok(runtime) if runtime.runtime_flavor() == RuntimeFlavor::MultiThread => {
            task::block_in_place(|| runtime.block_on(future))
        }
        // A single-threaded runtime, as in `#[laravel::test]`, can't make progress while its only
        // thread waits, so the future gets a runtime and a thread of its own.
        _ => wait_on_new_thread(future),
    }
}

fn wait_on_new_thread<T, F>(future: F) -> laravel::Result<T>
where
    T: Send,
    F: Future<Output = laravel::Result<T>> + Send,
{
    let context = Context::current();

    thread::scope(|scope| {
        let waiting = scope.spawn(move || {
            let runtime = Builder::new_current_thread().enable_all().build()?;
            match context {
                Some(context) => runtime.block_on(context.scope(future)),
                None => runtime.block_on(future),
            }
        });

        waiting
            .join()
            .unwrap_or_else(|panic| panic::resume_unwind(panic))
    })
}
