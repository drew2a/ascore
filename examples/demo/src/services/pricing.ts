import { add, type Money } from '../domain/money';
import type { Order } from '../domain/order';

export function total(order: Order): Money {
  return order.lines
    .map((line) => ({ cents: line.price.cents * line.quantity, currency: line.price.currency }))
    .reduce(add, { cents: 0, currency: 'EUR' });
}
