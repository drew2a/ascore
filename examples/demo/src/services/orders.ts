import type { Order } from '../domain/order';
import { total } from './pricing';

const orders: Order[] = [];

export function listOrders(): Order[] {
  return orders;
}

export function largest(): Order | undefined {
  return [...orders].sort((a, b) => total(b).cents - total(a).cents)[0];
}
