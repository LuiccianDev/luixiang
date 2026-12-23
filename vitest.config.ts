import { defineConfig, mergeConfig } from 'vitest/config';
import viteConfig from './vite.config.ts';

export default defineConfig((configEnv) => {
  const resolvedViteConfig =
    typeof viteConfig === 'function' ? viteConfig(configEnv) : viteConfig;

  return mergeConfig(
    resolvedViteConfig,
    defineConfig({
      test: {
        setupFiles: ['./src/test/setup.ts'],
        projects: [
          {
            extends: true,
            test: {
              name: 'node',
              environment: 'node',
              include: [
                'src/config/**/*.test.ts',
                'src/engine/**/*.test.ts',
              ],
            },
          },
          {
            extends: true,
            test: {
              name: 'dom',
              environment: 'happy-dom',
              include: ['src/**/*.test.{ts,tsx}'],
              exclude: [
                'src/config/**/*.test.ts',
                'src/engine/**/*.test.ts',
              ],
            },
          },
        ],
        coverage: {
          provider: 'v8',
          include: ['src/**/*.{ts,tsx}'],
          exclude: [
            'src/**/*.test.{ts,tsx}',
            'src/test/**',
            'src/**/*.d.ts',
          ],
          reporter: ['text', 'html', 'json-summary'],
        },
      },
    })
  );
});
