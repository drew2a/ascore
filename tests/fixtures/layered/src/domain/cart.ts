import { Product } from './product.js';
export class Cart {
  items: Product[] = [];
  add(p: Product): number {
    this.items.push(p);
    return this.items.length;
  }
}
