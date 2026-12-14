import { Product } from './product.js';
import type { CartLine } from '../types/cart.js';
export class Cart {
  lines: CartLine[] = [];
  add(p: Product): number {
    this.lines.push({ id: p.id, qty: 1 });
    return this.lines.length;
  }
}
