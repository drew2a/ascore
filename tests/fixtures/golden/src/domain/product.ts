import { toCents } from '../lib/money.js';
export interface Priced {
  cents: number;
}
export class Product implements Priced {
  cents: number;
  constructor(public id: number) {
    this.cents = toCents(id);
  }
}
