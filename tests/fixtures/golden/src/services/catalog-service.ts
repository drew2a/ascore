import { Product } from '../domain/product.js';
import { openDb } from '../infra/db.js';
import { priceOf } from './pricing-service.js';
export function listProducts(): number[] {
  openDb();
  return [priceOf(new Product(1))];
}
