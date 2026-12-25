pub struct Product {
    pub name: String,
    pub description: String,
    pub price: f64,
    pub quantity: u32,
}

impl Product {
    pub fn new(
        name: String,
        description: String,
        price: f64,
        quantity: u32,
    ) -> Product {
        Product {
            name,
            description,
            price,
            quantity,
        }
    }

    pub fn display(&self) {
        println!("\nProduct Name: {}", self.name);
        println!("Description: {}", self.description);
        println!("Price: Rs. {:.2}", self.price);
        println!("Quantity: {}", self.quantity);
    }
}