import express from 'express';

const app = express();
app.get('/status', (_req, res) => res.json({ ok: true }));
