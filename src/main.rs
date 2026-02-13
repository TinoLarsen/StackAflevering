mod stack;
use crate::stack::Stack;

fn main() {
let mut stack = Stack::new();


    for i in 1..1000{
        stack.push(i);

        println!("Når den har pushed {:4}; er længden; {:4} og kapaciteten:  {:4} )",i, stack.length(), stack.capacity())
    }

    stack.push(10);
    stack.push(20);
    stack.push(31);

    println!("{:?}", stack.peek());
    println!("Pop: {:?}", stack.pop());
    println!("Length: {}", stack.length());

    stack.push(40);
    println!("{:?}", stack.peek());
    println!("pop: {:?}", stack.pop());
    println!("length: {}", stack.length());



}
