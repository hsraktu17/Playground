import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// The page talks to the Eden server through this dev server. Which Eden?
// EDEN_URL if set, otherwise whichever of the usual ports answers.
async function findEden() {
  const tries = [process.env.EDEN_URL, 'http://127.0.0.1:7777', 'http://127.0.0.1:7778'].filter(Boolean);
  for (const url of tries) {
    try {
      const r = await fetch(url + '/status', { signal: AbortSignal.timeout(1500) });
      if (r.ok) return url;
    } catch {}
  }
  return tries[0];
}

export default defineConfig(async () => {
  const eden = await findEden();
  console.log(`  Eden server: ${eden}`);
  return {
    plugins: [react()],
    server: { port: 5199, strictPort: true, proxy: { '/api': { target: eden, changeOrigin: true, rewrite: p => p.replace(/^\/api/, '') } } },
  };
});
