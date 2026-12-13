import express from 'express';
import { readUser } from '../../shared/src/api';

const app = express();
app.get('/api/users', (_req, res) => res.json(readUser()));
