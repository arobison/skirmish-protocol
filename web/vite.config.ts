import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [
    {
      // The deployed Worker stamps the build into `{{BUILD}}` (crates/server).
      // `npm run dev` has no Worker, so it shows a local build: `dev`.
      name: 'local-build-id',
      apply: 'serve',
      transformIndexHtml: (html) => html.replaceAll('{{BUILD}}', 'dev'),
    },
  ],
  // The page reads the starter files from data/ at the repository root.
  server: { fs: { allow: ['..'] } },
  // three.js with the WebGPU renderer is about 850 kB on its own.
  build: { target: 'es2022', chunkSizeWarningLimit: 1000 },
  test: {
    include: ['src/**/*.test.ts'],
    // Tests run without a GPU (ADR 0025): DOM tests opt into happy-dom
    // with a `@vitest-environment happy-dom` comment.
    environment: 'node',
  },
});
