// 1357. Apply Discount Every n Orders
// https://leetcode.com/problems/apply-discount-every-n-orders/

use std::cell::Cell;
use std::collections::HashMap;

struct Cashier {
    n: i32,
    discount: i32,
    prices: HashMap<i32, i32>,
    customer: Cell<i32>,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let prices: HashMap<i32, i32> = products.into_iter().zip(prices).collect();
        Cashier {
            n,
            discount,
            prices,
            customer: Cell::new(0),
        }
    }

    fn get_bill(&self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut bill = 0.0;
        for (p, a) in product.iter().zip(&amount) {
            bill += self.prices.get(p).copied().unwrap_or_default() as f64 * f64::from(*a);
        }
        let customer = self.customer.get() + 1;
        self.customer.set(customer);
        if customer % self.n == 0 {
            bill *= f64::from(100 - self.discount) / 100.0;
        }
        bill
    }
}

/**
 * Your Cashier object will be instantiated and called as such:
 * let obj = Cashier::new(n, discount, products, prices);
 * let ret_1: f64 = obj.get_bill(product, amount);
 */
#[cfg(test)]
mod tests {
    use crate::medium::apply_discount_every_n_orders::Cashier;

    #[test]
    fn test_cashier() {
        let cashier = Cashier::new(
            3,
            50,
            vec![1, 2, 3, 4, 5, 6, 7],
            vec![100, 200, 300, 400, 300, 200, 100],
        );
        // 1st customer, no discount. bill = 1 * 100 + 2 * 200 = 500.
        assert_eq!(cashier.get_bill(vec![1, 2], vec![1, 2]), 500.0);
        // 2nd customer, no discount. bill = 10 * 300 + 10 * 100 = 4000.
        assert_eq!(cashier.get_bill(vec![3, 7], vec![10, 10]), 4000.0);
        // 3rd customer, 50% discount. 1600 * ((100 - 50) / 100) = 800.
        assert_eq!(
            cashier.get_bill(vec![1, 2, 3, 4, 5, 6, 7], vec![1, 1, 1, 1, 1, 1, 1]),
            800.0
        );
        // 4th customer, no discount.
        assert_eq!(cashier.get_bill(vec![4], vec![10]), 4000.0);
        // 5th customer, no discount.
        assert_eq!(cashier.get_bill(vec![7, 3], vec![10, 10]), 4000.0);
        // 6th customer, 50% discount. 14700 * ((100 - 50) / 100) = 7350.
        assert_eq!(
            cashier.get_bill(vec![7, 5, 3, 1, 6, 4, 2], vec![10, 10, 10, 9, 9, 9, 7]),
            7350.0
        );
        // 7th customer, no discount.
        assert_eq!(cashier.get_bill(vec![2, 3, 5], vec![5, 3, 2]), 2500.0);
    }
}
