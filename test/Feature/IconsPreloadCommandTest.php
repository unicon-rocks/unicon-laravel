<?php

declare(strict_types=1);

namespace Unicon\Test\Feature;

use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Storage;
use PHPUnit\Framework\Attributes\Test;
use Unicon\Test\TestCase;

class IconsPreloadCommandTest extends TestCase
{
    private string $directory;

    protected function setUp(): void
    {
        parent::setUp();

        $this->directory = sys_get_temp_dir() . '/unicon-' . bin2hex(random_bytes(8));
        mkdir($this->directory . '/resources/views', recursive: true);

        Storage::fake('local');
        Http::preventStrayRequests();
        Http::fake(['api.iconify.design/*' => Http::response($this->icon)]);

        // The command searches the application's base path for Blade files.
        $this->app->setBasePath($this->directory);
    }

    protected function tearDown(): void
    {
        parent::tearDown();

        (new Filesystem())->deleteDirectory($this->directory);
    }

    #[Test]
    public function it_skips_views_without_icons()
    {
        $this->createView('empty', '<p>There are no icons here.</p>');
        $this->createView('icon', '<x-icon name="heroicons:clock" />');

        $this->artisan('icons:preload')->assertSuccessful();

        $this->assertPreloaded(['heroicons/clock']);
    }

    #[Test]
    public function it_finds_the_name_at_any_position()
    {
        $this->createView('icons', <<<'BLADE'
            <x-icon class="size-6" name="heroicons:clock" />
            <x-icon @click="items.map(item => item.id)" name='mdi:home' />
            <x-icon
                data-name="ignored"
                name="lucide:star"
            />
            BLADE);

        $this->artisan('icons:preload')->assertSuccessful();

        $this->assertPreloaded(['heroicons/clock', 'lucide/star', 'mdi/home']);
    }

    #[Test]
    public function it_ignores_dynamic_names()
    {
        $this->createView('icons', <<<'BLADE'
            <x-icon name="{{ $icon }}" />
            <x-icon name="heroicons:{{ $icon }}" />
            <x-icon :name="$icon" />
            <x-icon name="heroicons:clock" />
            BLADE);

        $this->artisan('icons:preload')->assertSuccessful();

        $this->assertPreloaded(['heroicons/clock']);
    }

    #[Test]
    public function it_ignores_other_components()
    {
        $this->createView('icons', <<<'BLADE'
            <x-icon-button name="save" />
            <x-icon class="size-6" /> <x-input name="email" />
            <x-icon name="heroicons:clock" />
            BLADE);

        $this->artisan('icons:preload')->assertSuccessful();

        $this->assertPreloaded(['heroicons/clock']);
    }

    private function createView(string $name, string $contents): void
    {
        file_put_contents("{$this->directory}/resources/views/{$name}.blade.php", $contents);
    }

    /**
     * Asserts that exactly these icons were downloaded and cached.
     */
    private function assertPreloaded(array $icons): void
    {
        $urls = Http::recorded()
            ->map(fn(array $record) => $record[0]->url())
            ->sort()
            ->values()
            ->all();

        $this->assertSame(
            array_map(fn(string $icon) => "https://api.iconify.design/{$icon}.svg", $icons),
            $urls,
        );

        foreach ($icons as $icon) {
            Storage::disk('local')->assertExists("icons/{$icon}.svg");
        }
    }
}
