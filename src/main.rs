
mod product;

use product::Product;
use std::io;

fn main() {
    let mut inventory: Vec<Product> = Vec::new();

    // Manager Login
    let username = "admin";
    let password = "admin123";

    println!("===== RUSTY STORE =====");
    println!("Manager Login");

    let mut input_username = String::new();
    let mut input_password = String::new();

    println!("Enter Username:");
    io::stdin().read_line(&mut input_username).unwrap();

    println!("Enter Password:");
    io::stdin().read_line(&mut input_password).unwrap();

    if input_username.trim() != username
        || input_password.trim() != password
    {
        println!("Invalid username or password!");
        return;
    }

    println!("\nLogin Successful!");
    println!("Welcome, Manager.");

    // Main Menu
    loop {
        println!("\n===== MAIN MENU =====");
        println!("1. Add Product");
        println!("2. View Inventory");
        println!("3. Edit Product");
        println!("4. Delete Product");
        println!("5. Record Sale");
        println!("6. Record Purchase");
        println!("7. Reports");
        println!("8. Exit");

        let mut choice = String::new();
        println!("\nEnter your choice:");
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            // Add Product
            "1" => {
                let mut name = String::new();
                let mut description = String::new();
                let mut price = String::new();
                let mut quantity = String::new();

                println!("Enter Product Name:");
                io::stdin().read_line(&mut name).unwrap();

                println!("Enter Description:");
                io::stdin().read_line(&mut description).unwrap();

                println!("Enter Price:");
                io::stdin().read_line(&mut price).unwrap();

                println!("Enter Quantity:");
                io::stdin().read_line(&mut quantity).unwrap();

                let price: f64 = match price.trim().parse() {
                    Ok(v) if v > 0.0 => v,
                    _ => {
                        println!("Invalid price!");
                        continue;
                    }
                };

                let quantity: u32 = match quantity.trim().parse() {
                    Ok(v) if v > 0 => v,
                    _ => {
                        println!("Invalid quantity!");
                        continue;
                    }
                };

                let product = Product::new(
                    name.trim().to_string(),
                    description.trim().to_string(),
                    price,
                    quantity,
                );

                inventory.push(product);
                println!("Product added successfully!");
            }

            // View Inventory
            "2" => {
                if inventory.is_empty() {
                    println!("Inventory is empty!");
                } else {
                    println!("\n===== INVENTORY =====");

                    for product in &inventory {
                        product.display();
                    }
                }
            }

            // Edit Product
            "3" => {
                println!("Enter product name to edit:");
                let mut name = String::new();
                io::stdin().read_line(&mut name).unwrap();

                let name = name.trim();

                if let Some(product) =
                    inventory.iter_mut().find(|p| p.name == name)
                {
                    let mut price = String::new();
                    let mut quantity = String::new();

                    println!("Enter new price:");
                    io::stdin().read_line(&mut price).unwrap();

                    println!("Enter new quantity:");
                    io::stdin().read_line(&mut quantity).unwrap();

                    match (
                        price.trim().parse::<f64>(),
                        quantity.trim().parse::<u32>(),
                    ) {
                        (Ok(p), Ok(q)) if p > 0.0 && q > 0 => {
                            product.price = p;
                            product.quantity = q;
                            println!("Product updated successfully!");
                        }
                        _ => println!("Invalid price or quantity!"),
                    }
                } else {
                    println!("Product not found!");
                }
            }

            // Delete Product
            "4" => {
                println!("Enter product name to delete:");
                let mut name = String::new();
                io::stdin().read_line(&mut name).unwrap();

                let name = name.trim();
                let old_length = inventory.len();

                inventory.retain(|p| p.name != name);

                if inventory.len() < old_length {
                    println!("Product deleted successfully!");
                } else {
                    println!("Product not found!");
                }
            }

            // Record Sale - Coming next
            "5" => println!("Sales feature will be implemented next."),

            // Record Purchase - Coming next
            "6" => println!("Purchase feature will be implemented next."),

            // Reports - Coming next
            "7" => println!("Reports feature will be implemented next."),

            // Exit
            "8" => {
                println!("Thank you for using Rusty Store!");
                break;
            }

            _ => println!("Invalid choice! Try again."),
        }
    }
}
