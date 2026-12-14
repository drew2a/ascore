import { Product } from '../domain/product.js';
import { listProducts } from './catalog-service.js';
export function priceOf(p: Product): number {
  return p.id + listProducts().length;
}
