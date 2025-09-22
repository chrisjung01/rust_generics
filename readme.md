# Rust Generics and Traits Example

## Overview

This project demonstrates the power and flexibility of Rust's generics and traits system through a practical example of a mathematical service that can work with different types of calculators.

## What This Project Does

The project implements a `MathService` that uses generics to work with any type that implements the `Calculator` trait. This allows for:

- **Type Safety**: The compiler ensures that only valid calculator types can be used
- **Code Reusability**: The same service logic works with different calculator implementations
- **Testability**: Easy to create mock implementations for testing

## Key Components

### 1. Calculator Trait
```rust
pub trait Calculator {
    fn calculate(&self, input: i32) -> i32;
}
```
Defines the contract that any calculator must implement.

### 2. Concrete Implementations
- **Adder**: Adds 10 to the input
- **Multiplier**: Multiplies the input by 10

### 3. Generic MathService
```rust
pub struct MathService<T: Calculator> {
    calc: T,
}
```
The service is generic over any type `T` that implements the `Calculator` trait.

## Why We Built This

This example was created to explore and understand:

1. **Rust's Type System**: How generics provide compile-time type safety
2. **Trait-Based Design**: How traits enable polymorphism without runtime overhead
3. **Testing with Mocks**: How to create test doubles for isolated unit testing
4. **Dependency Injection**: How to inject different implementations into the same service

## What I Learned

### 1. Generics in Rust
- Generics allow writing code that works with multiple types while maintaining type safety
- The `<T: Trait>` syntax constrains generic types to implement specific traits
- This provides compile-time guarantees about what methods are available

### 2. Trait-Based Polymorphism
- Traits define shared behavior across different types
- Unlike inheritance, traits can be implemented for any type, including built-in types
- This enables more flexible and composable designs

### 3. Testing with Mocks
- Creating mock implementations is straightforward in Rust
- The trait system makes it easy to substitute real implementations with test doubles
- This enables isolated unit testing without external dependencies

### 4. Zero-Cost Abstractions
- Rust's generics and traits compile to efficient code with no runtime overhead
- The compiler monomorphizes generic code, creating specialized versions for each concrete type

## Running the Project

```bash
# Compile and run
cargo run

# Run tests
cargo test
```

## Expected Output

```
Starting main
Creating MathService
Creating MathService
Running add service
Running calculator
Calculating adder
Adder: 15
Running multiplier service
Running calculator
Calculating multiplier
Multiplier: 50
```

## Test Results

The project includes unit tests that verify:
- The service works correctly with mock implementations
- The generic system properly constrains types
- Mock objects can be used for isolated testing

This project serves as a foundation for understanding how Rust's type system enables safe, efficient, and testable code through generics and traits.
