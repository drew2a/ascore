import { addProduct } from '@/services/cart-service';
import { formatMoney } from '../../lib/format.js';
import type { CartLine } from '@/types/cart';
export class CartView {
  lines: CartLine[] = [];
  total(): string {
    return formatMoney(addProduct(0));
  }
}
