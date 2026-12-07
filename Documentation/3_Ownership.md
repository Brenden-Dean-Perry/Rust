# Ownership

## Motivating Problem
The are many low-level languages that let you control the memory such as C and C++.

These languages allow you to reserve a part of memory and when you are finished with this part of memory you can free this memory. This often leads to bugs becuase you might have free the memory more than once or you might forget to free the memory.

This was solved by most modern programming language though what is called the garbage collector, which is a program that runs at runtime to clean up the memory automatically. So what the problem? Garbage collection can be inefficient at cleaning up memory. If you know what needs to be freed, it is much faster to directly free that memory when you are done using it. Rather than waiting until the garbage collector decides to free it. This inefficiecy can lead to memory bloat.

Since garbage collection happens at run time, program uses time to pause code execution to clean up memory. Therefore, a portion of program slowness is directly a conseqeunce of the garbage collector.

## Solution (Ownership)
Rust solved this problem of memory management through a concept known as ownership.

Ownership is enforced at compile time.

In Rust, every value has a single owner and there can only be a single owner at a time.

As we talk about ownership we have to discuss borrowing and references.

Borrowing, in a nutshell, allows you to temporally borrow references to values. This enables safe, concurrent access without sacrificing memory safety. 


<u>The owner of a value is the variable or data structure that holds it and is responsible for allocating and freeing the memory used to store that data.</u>

## Rust's 3 Rules of Ownership
1. Each value in Rust has an owner.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value will be dropped.

We will explorer these three rules in greater depth below. First, let's review a few necessary basic concepts.

## Review of Scope
There is global and local scope.

1. Global scope - Assessible throughout the entire program
2. Local scope - Assessible only within a particular function or block of code. It is not accessable outside.

``` rust
{ 
    // s is not valid here. It is not yet declared.

    let s = "hello"; // s is valid from this point forward. 
    // s is the owner of the string and the corresponding memory.

    // do stuff with s

} // this scope is now owner, and s is no longer vaild
```

## Review of stack versus heap
### Stack Memory
- Last in, first out (to execute)
- All data stored on the stack must have known, fixed size
- Pushing to the stack is faster than allocating to the heap, becuase the location for new data is always at the top of the stack (easily assessible).
- Types of unknown size will get allocated to the heap and a pointer to the value is pushed to the stack, becuase a pointer is fixed size .

### Heap memory
- Data of no known, fixed size belongs here.
- Allocating data on the heap will return a pointer (an address to location where data has been allocated)
- Allocating on the heap is slower than pushing to the stack
- Accessing data on the heap is also slower, as it has to be accessed using a pointer which points to another address in memory.

(Example: Strings are mutable therefore the size can change. Strings are stored on the heap with a pointer recorded on the stack.)

All variables and their size in a program must be known at compile time. This is achievable since all variables and functions are recorded on the stack. Of course, some variables might point to dynamically sized elements on the heap (discovered at runtime), but sizes on stack memory are needed at compile time. This is helpful to remember.

Variables that point to the heap usually record 4 elements: the name of the variable, a pointer, len, and capacity.

### Copy vs Move
- Scalar values with fixed sizes (standard, primitive data types) will automatically get copied in the stack. Copying here is cheap.
- Dynamically sized data (on the heap) won't get copied, but moved, copying would be too expensive.

``` rust
let x = 5; // here 5 is an i32 (fixed sized integer). So it lives in the stack.

let y = x; // y gets a copy of the value 5 in the stack.

// y and x would point to different memory locations
```

``` rust
let s1 = String::from("hello");
let s2 = s1;  // ownership transfer (per below)
```
Since s1 is a dynamically sized object, the value lives on the heap. s1 only stores a pointer.

Setting s2 = s1 means that s2 gets the pointer to the memory address location on the heap. So s1 and s2 would technically point to the same location.

This would violate the rule that their can only be one owner at a time. So Rust will drop s1. And therefore, s2 will be the new (and only owner) of the data. This avoids any issues with dangling pointers.

#### Deep copy
In the case where we want multiple copies, we must perform a deep copy on the data allocated on the heap.

``` rust
let s1 = String::from("hello");
let s2 = s1.clone();  // data duplicated. No ownership transfer.

// s1 and s2 are still both accessible at this point since ownership isn't transferred. 
```
Two versions of the string now exist on the heap with each variable pointing to a different version of heap memory.

``` rust
fn main(){
    let s = String::from("hello"); // s comes into scope

    takes_ownership(s); // s's values moves into the function
    // and so it is no longer valid here

    let x = 5; // x comes into scope
    makes_copy(x); // x would move into the function but primative data types of defined length are allocated on the stack so it is copied. 

    // It is still ok to use x afterwards, here.

    let s1 = gives_ownership(); // gives_ownership moves its value into s1.

    let s2 = String::from("hello"); // s2 comes into scope

    let s3 = takes_and_gives_back(s2); // s2 ownership is transferred into the function, which returns the ownership to s3.
    
    // Here s2 has moved out of scope and is no longer accessible 

}
// Here, s3, s1, x, and then s goes out of scope in the order they entered the stack.

fn takes_ownership(some_string: String){ // some_string comes into scope
    println!("{}", some_string);
} 
// Here, some_string goes out of scope and 'drop' i called. The backing memory is freed.

fn makes_copy(some_integer: i32){ // some integer comes into scope
    println!("{}", some_integer);
} 
// Here, some_integer goes out of scope.

// gives_ownership will move its return value to the function that calls it.
fn gives_ownership() -> String{
    let some_string = String::from("yours"); // some string comes into scope
    some_string // some_string is returned and moves out to the calling function
}

fn takes_and_gives_back(a_string: String) -> String{
    a_string // a_string is returned and oves out to the calling function
}
```



## Ownership continued...

``` rust 
fn main(){
    let s1 = String::from("RUST");
    // s1 is the owner of the string "RUST" on the heap.
    // As mentioned, s1 doesn't hold the string data.
    // It technically holds a pointer to a memory addres to the string on the heap.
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