import { cartSize } from '../cart/cart.js';
import { taxFor } from './tax.js';
export function placeOrder(): number {
  return cartSize() + taxFor(10);
}
export function latestOrderId(): string {
  return 'o1';
}
