import express from 'express';

const app = express();
const prefix = '/api';
app.get(prefix + '/:id', (_req, res) => res.json({}));
app.get(`/api/${prefix}`, (_req, res) => res.json([]));
