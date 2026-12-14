export interface Money {
  cents: number;
  currency: string;
}

export function add(a: Money, b: Money): Money {
  return { cents: a.cents + b.cents, currency: a.currency };
}

import { total } from '../services/pricing';
import type { Order } from './order';

export function isFree(order: Order): boolean {
  return total(order).cents === 0;
}
