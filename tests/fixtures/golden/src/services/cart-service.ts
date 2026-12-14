import { Cart } from '../domain/cart.js';
import { Product } from '../domain/product.js';
import { openDb } from '../infra/db.js';
import type { CartLine } from '../types/cart.js';
export function addProduct(id: number): number {
  openDb();
  const line: CartLine = { id, qty: 1 };
  return new Cart().add(new Product(line.id));
}
