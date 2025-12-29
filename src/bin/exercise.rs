#[derive(Debug)]
struct SupermarketItem {
    name: String,
    price: f64
}

#[derive(Debug)]
struct ShoppingCart {
    items: Vec<SupermarketItem>
}

impl ShoppingCart {
    fn traverse_items<F>(&mut self, mut operation: F)
    where F: FnMut(&mut SupermarketItem) {
        for item in &mut self.items {
            operation(item)
        }
    }

    fn checkout<F>(mut self, operation: F)
    where F: FnOnce(ShoppingCart)
    {
        operation(self)
    }
}

fn main() {
    let mut cart = ShoppingCart {items: vec![
       SupermarketItem { name: String::from("APPLE"), price: 3.99 },
       SupermarketItem { name: String::from("BANANA"), price: 2.99 },
    ]};

    cart.traverse_items(|item| item.price *= 0.85);
    cart.traverse_items(|item| item.name = item.name.to_lowercase());

    let mut total_price = 0.0;
    cart.checkout(|mut cart| {
        println!("{cart:?}");
        cart.traverse_items(|item| total_price += item.price)
    });

    println!("Total price: ${total_price:.2}");
}