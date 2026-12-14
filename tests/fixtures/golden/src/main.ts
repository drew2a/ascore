import { App } from './ui/app.js';
import { openDb } from '@/infra/db';
openDb();
export const main = new App();
