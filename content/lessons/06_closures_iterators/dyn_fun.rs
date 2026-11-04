use std::println;

trait Drive {
    fn drive(&self);
}

#[derive(Default)]
struct Car;
#[derive(Default)]
struct Bike;

// Technically possible, but no way to construct it legally
#[allow(dead_code)]
struct Storage {
    pub capacity: i32,
    pub vehicle: dyn Drive,
}

impl Drive for Car {
    fn drive(&self) {
        println!("Car drives!");
    }
}

impl Drive for Bike {
    fn drive(&self) {
        println!("Bike drives!");
    }
}

fn drive(vehicle: Box<dyn Drive>) {
    vehicle.drive();
}

fn other_drive(vehicle: &dyn Drive) {
    vehicle.drive();
}

// Function arguments must have a size known at a compile time
// fn illegal_drive(vehicle: dyn Drive) {
//     vehicle.drive();
// }

fn main() {
    drive(Box::new(Car::default()));
    other_drive(&Bike::default());
}
