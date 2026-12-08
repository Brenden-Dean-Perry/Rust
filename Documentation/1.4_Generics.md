# Generics

Placeholds for concrete types.

Enables writing more reusable and flexiable code.

Avoids having duplicate code for different types.

Zero cost abstraction, Rust compiler will compile time fill out generics with concrete types.

``` rust
struct A; // Concrete type
struct S(A); // Concrete type
struct Sgen<T>(T); // Generic type

fn regular_fn(_s: S){}

fn generic_specified_type(_s: SGen<A>){}

fn generic_specified_i32(_s: SGen<i32>){}

fn generic<T>(_s: SGen<T>){}

fn main(){
    regular_fn(S);

    generic_specified_i32(SGen(7));

    generic::<char>(SGen('A')); // explicit type declaration

    generic(SGen('A')); // generic type inference will work

     generic(SGen(5));
}
```

```rust
//std::ops::Add<Output = T> is a trait bound. That ensures that only types that implement the add method (+) can be used as the generic type T in this method. 
fn sum<T: std::ops::Add<Output = T>>(a: T, b: T) -> T{
    a + b
}

fn main(){
    assert_eq!(5, sum(2i8, 3i8)); //i8
    assert_eq!(50, sum(20, 30)); //i32
    assert_eq!(2.46, sum(1.23, 1.23)); //f64
    println!("Success");
}
```

Multiple types:
```rust
struct Point<T, U>{
    x: T,
    y: U
}

fn main(){
    let p: Point<i32, String> = Point{x: 5, y: "hello".to_string()};

    println!("Success!");
}
```

With method implementations:
```rust
struct Val<T>{
    val: T,
}

impl<T> Val<T>{
    fn value(&self) -> T{
        &self.val
    }
}

fn main(){
    let x: Val<f64> = Val{ val: 3.0}
    let y: Val<String> = Val{val: "hello".to_string()};

    println!("{}, {}", x.value(), y.value());
}
```

Many needed types example:

```rust
struct Point<T, U>{
    x: T,
    y: U,
}

impl<T, U> Point<T, U>{
    fn mixup<V,W>(&self, other: Point<V, W>) -> Point<T, W>{
        Point{
            x: &self.x,
            y: other.y
        }
    }
}

fn main(){
    let p1: Point<i32, i32> = Point{x: 5, y: 10};
    let p2: Point<&str, char> = Point{x: "Hello", y: 'w');

    let p3: Point<i32, char> = p1.mixup(p2);

    assert_eq!(p3.x, 5);
    assert_eq!(p3.y, 'w');

    println!("Success");
}
```

## Constant Generics

Constant Generics contain a type parameter that represents a compile-time constant value.

They allow you to write generic code that operates on values in cases where you need to pass along a constant value.

Used for array sizes, bit width, and other constant values.

Example:

``` Rust 
struct Array<T, const N: usize>{
    data: [T; N]
}

fn main(){
    let arrays: [Array<i32, 3>; 3] = {
        Array{
            data: [1, 2, 3],
        },
        Array{
            data: [4, 5, 6],
        },
        Array{
            data: [7, 8, 9]
        }
    }

    let floats: [Array<f64, 2>; 3] = {
        Array{ data: [1.0, 2.0]},
        Array{ data: [3.0, 4.0]},
        Array{ data: [5.0, 6.0]}
    }
}
```