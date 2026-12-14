import { Cart } from '../domain/cart.js';
import { Product } from '../domain/product.js';
export function addProduct(id: number): number {
  return new Cart().add(new Product(id));
}
