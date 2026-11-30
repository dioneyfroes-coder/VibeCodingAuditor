import Fastify from 'fastify';

const app = fastify();
app.get('/saude', async () => ({ ok: true }));
