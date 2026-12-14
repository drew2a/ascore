import type { Money } from './money';

export interface OrderLine {
  title: string;
  price: Money;
  quantity: number;
}

export interface Order {
  id: string;
  lines: OrderLine[];
}
