import type { ProductInfo } from './product.js';
export interface CartLine {
  id: number;
  qty: number;
  info?: ProductInfo;
}
export type Cart = CartLine[];
