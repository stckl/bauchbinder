import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';
import renderer from 'vite-plugin-electron-renderer';
import { resolve } from 'path';

export default defineConfig({
  base: './',
  plugins: [
    vue(),
    renderer({
      nodeIntegration: true,
    }),
  ],
  build: {
    rollupOptions: {
      external: ['electron'],
      input: {
        main: resolve(__dirname, 'index.html'),
        h5: resolve(__dirname, 'bauchbinde_h5.html'),
      },
    },
  },
  server: {
    port: 3000,
    strictPort: true,
  },
});