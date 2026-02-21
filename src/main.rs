
use std::rc::{self, Rc};
use std::cell::RefCell;


fn main() {

    println!("Welcome to a simple program to learn memory management in Rust");

    // Ownership

    //  Ownership has these rules : 
    // 1) Each value has a single owner (a variable).
    // 2) When the owner goes out of scope, the value is dropped.
    // 3) You can transfer ownership (move) or temporarily lend it with references (borrowing).

    // let s1: String = String::from("Ownership example");

    // let s2 = s1; // s1 moved
    // println!("Ownership transferred to : {}", s2);

    // Borrowing

    // Important rule : Borrowing: &T (many immutable borrows) or &mut T (one mutable borrow, exclusive).
    let s3: String = String::from("Borrowing Example");  
    borrow_demo(&s3); 

    // Mutable Borrowing
    let mut  s4: String = String::from("Hello");

    mutate_demo(&mut s4);

    
    println!("After mutation : {}", s4);


    // Lifetimes
    let result;
    let a = String::from("abcd");

    {
        let b = String::from("xyz");
        result = longest(&a, &b);
        println!("Longest string: {}", result);
    }


    // Box (heap allocation)
    let boxed = Box::new(42);
    println!("Boxed value: {}", boxed);
 
    // Rc (reference-counted pointer)
    let rc_val = Rc::new(String::from("Shared"));
    let rc_clone = Rc::clone(&rc_val);
    println!("Rc values: {}, {}", rc_val, rc_clone);
    println!("Ref count: {}", Rc::strong_count(&rc_val));
 
    // RefCell (interior mutability)
    let cell = RefCell::new(100);
    *cell.borrow_mut() += 50;
    println!("RefCell value: {}", cell.borrow());



}



fn borrow_demo(s: &String) {
    println!("Borrowed: {}", s);
}

fn mutate_demo(s: &mut String) {
    s.push_str(" World");

}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
