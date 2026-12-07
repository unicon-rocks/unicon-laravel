// Loaded in the head, so that the page never flashes in the wrong theme.
const root = document.documentElement;
const systemIsDark = matchMedia('(prefers-color-scheme: dark)');

function applyTheme() {
    root.dataset.theme = localStorage.getItem('theme') ?? (systemIsDark.matches ? 'dark' : 'light');

    for (const toggle of document.querySelectorAll('.theme-toggle')) {
        toggle.setAttribute('aria-pressed', root.dataset.theme === 'dark');
    }
}

applyTheme();
systemIsDark.addEventListener('change', applyTheme);
document.addEventListener('DOMContentLoaded', applyTheme);

document.addEventListener('click', (event) => {
    if (event.target.closest('.theme-toggle')) {
        localStorage.setItem('theme', root.dataset.theme === 'dark' ? 'light' : 'dark');
        applyTheme();
    }
});
