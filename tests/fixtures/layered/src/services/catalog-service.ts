import { Product } from '../domain/product.js';
export function listProducts(): Product[] {
  return [new Product(1)];
}
