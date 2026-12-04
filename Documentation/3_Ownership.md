# Ownership

## Motivating Problem
The are many low-level languages that let you control the memory such as C and C++.

These languages allow you to reserve a part of memory and when you are finished with this part of memory you can free this memory. This often leads to bugs becuase you might have free the memory more than once or you might forget to free the memory.

This was solved by most modern programming language though what is called the garbage collector, which is a program that runs at runtime to clean up the memory automatically. So what the problem? Garbage collection can be inefficient at cleaning up memory. If you know what needs to be freed, it is much faster to directly free that memory when you are done using it. Rather than waiting until the garbage collector decides to free it. This inefficiecy can lead to memory bloat.

Since garbage collection happens at run time, program uses time to pause code execution to clean up memory. Therefore, a portion of program slowness is directly a conseqeunce of the garbage collector.

## Solution (Ownership)
Rust solved this problem of memory management through a concept known as ownsership.

In Rust, every value has a single owner and there can only be a single owner at a time.

As we talk about ownership we have to discuss borrowing and references.

Borrowing, in a nutshell, allows you to temporally borrow references to values. This enables safe, concurrent access without sacrificing memory safety. 

## 3 Rules of Ownership
1. Each value in Rust has an owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value will be dropped.

``` rust 
fn main(){
    let s1 = String::from("RUST");
    // s1 is the owner of the string "RUST" on the heap.
}

// This function takes in, not a string, but a reference to a string.
fn calcuate_length(s: &String) -> usize{
    s.len();
}
```

Then we can use this new function, be notice we do not pass the string itself. 
Instead we pass a reference to the string.
```rust
fn main(){
    let s1 = String::from("RUST");
    let len = calculate_length(&s1);
}
```

So, our program is able to compute the length of a string by computing it on the reference to the string rather than by passing ownership.

Below is an example of passing ownership.
Here we pass the ownership of the string from s1 to s2.
```rust
fn main(){
    let s1 = String::from("RUST");
    let s2 = s1;
}
```

If we try to access s1 after ownership has been transferred, we will get an exception.

```rust
fn main(){
    let s1 = String::from("RUST");
    let s2 = s1;
    println!("{}", s1);
}
```

Output:
s1 does not exist.

## Refernece and Borrowing
References allows to to borrow values without taking the ownership.

Rust enables you to have immutable references and mutable references.

To borrow a variable, we simply add the "&" before the variable.

### Immutable Reference
One method is as follows:
``` rust
fn main(){
    let x: i32 = 5;
    let r: i32 = x;
}
```
However, this is not ideal since this simply transfers the ownership from own variable to another. This is bad for your memory. So instead, we should only set r to a reference of x, such as:

``` rust
fn main(){
    let _x: i32 = 5;
    let _r: &i32 = &_x; // Notice the &
}
```
### Mutable Reference
Mutable means a value is able to be modified.

Say we want to modify the value _r. To do this we could say:

``` rust
fn main(){
    let _x: i32 = 5;
    let _r: &i32 = &_x; // Notice the &
    *_r += 1; // "*" allows you to dereference. It Follows a reference or pointer to access the value it points to similar to C/C++.
}
```

However, this code still will not compile since rust cannot modify _r. You have to make your value (and the reference) mutable. For example:

``` rust
fn main(){
    let mut _x: i32 = 5;
    let _r: &i32 = &mut _x;
    *_r += 1;
}
```

Now we can mutate _r and it's underlying value.

This works:
``` rust
fn main(){
    let mut _x: i32 = 5;
    let _r: &mut i32 = &mut _x; // Mutable borrow starts here
    *_r += 1;   // Mutable borrow is last used here -> borrow ENDS!

    println!("{}", _x) // Safe! No active mutable borrows exist
}
```

This does not work:
(Remember you can have infinite immutable borrows but only one mutable borrow at a time.) 
``` rust
fn main(){
    let mut _x: i32 = 5;
    let _r: &mut i32 = &mut _x; // Mutable borrow starts here
    *_r += 1;

    println!("{}", _x)  // ERROR: Tries to immutably borrow `_x` while `_r` is still active!
    println!("{}", _r) // Mutable borrow is used here, so it must stay alive until this line
}
```
You can create multiple mutable borrows in the same function, just not concurrently. Once a mutable borrow is finished being used, you can create another one—or create immutable borrows again.

For example, here is the correct implementation:
``` rust
fn main() {
    let mut _x: i32 = 5; // _x has ownership
    let _r: &mut i32 = &mut _x; //_r borrows ownership.
    *_r += 1; // _r still has ownership

    println!("{}", _r); // Last use of `_r` -> mutable borrow ends here
    println!("{}", _x); // Now safe to read `_x` as mutable ownership transfers back to _x.
}
```

## Example Implementation

Now we are going to implement an example using a struct.

A <u>struct</u> is a data structure that allows you to group multiple fields together under one name.

``` rust
fn main(){
    let mut account: BankAccount = BankAccount{
        owner: "Alice".to_string(),
        balance: 150.55,
    };

    // immutable borrow to check balance
    account.check_balance();

     // mutable borrow to check balance
    account.withdraw(amount: 45.5)

     // immutable borrow to check balance
    account.check_balance();
}

struct BankAccount{
    owner: String,
    balance: f64,
} 

impl BankAccount{
    fn withdraw(&mut self, amount: f64){
        println!("Withdrawing {} from account owned by {}", amount, self.owner);
        self.balance -= amount;
    }

    fn check_balance(&self){
        println!("Account owned by {} has a balance of {}", self.owner, self.balance);
    }
}
```

The reason that main works is you can have only one mutable borrow or many immutable borrows. But you cannot have both at the same time. The reason it works is that the borrowing happens within the scope of the functions. So once the function finishes the borrow is released.

Therefore, there is no simulatanuos borrows.