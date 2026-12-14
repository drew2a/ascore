import type { Order } from '../domain/order';
import { total } from '../services/pricing';

export function renderList(orders: Order[]): string {
  return orders.map((order) => `${order.id}: ${total(order).cents}`).join('\n');
}
