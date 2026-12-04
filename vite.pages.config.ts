import { fileURLToPath } from 'node:url';

import tailwindcss from '@tailwindcss/vite';
import { wgslVitePlugin } from '@vgpu/wgsl/loader-vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite-plus';

// Builds the landing page as a static site for GitHub Pages, without the Rust server.
export default defineConfig({
    root: 'resources/pages',
    base: './',
    resolve: { alias: { '@': fileURLToPath(new URL('./resources/js', import.meta.url)) } },
    plugins: [react(), tailwindcss(), wgslVitePlugin()],
    build: { outDir: '../../dist/pages', emptyOutDir: true },
});
