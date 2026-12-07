import Fastify from 'fastify';

const app = fastify();
app.get('/health', async () => ({ ok: true }));
