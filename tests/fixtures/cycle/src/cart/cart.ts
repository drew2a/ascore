import { latestOrderId } from '../orders/order.js';
export function addToCart(item: string): string {
  return `${latestOrderId()}:${item}`;
}
export function cartSize(): number {
  return 1;
}
