pub trait Calculator {
    fn calculate(&self, input: i32) -> i32;
}

pub struct Adder;
impl Calculator for Adder {
    fn calculate(&self, input: i32) -> i32 {
        println!("Calculating adder");
        input + 10
    }
}

pub struct Multiplier;
impl Calculator for Multiplier {
    fn calculate(&self, input: i32) -> i32 {
        println!("Calculating multiplier");
        input * 10
    }
}

pub struct MathService<T: Calculator> {
    calc: T,
}

impl<T: Calculator> MathService<T> {
    pub fn new(calc: T) -> Self {
        println!("Creating MathService");
        Self { calc }
    }

    pub fn run(&self, x: i32) -> i32 {
        println!("Running calculator");
        self.calc.calculate(x)
    }
}

fn main() {
    println!("Starting main");
    let service_add = MathService::new(Adder);
    let service_mul = MathService::new(Multiplier);

    println!("Running add service");
    println!("Adder: {}", service_add.run(5)); // 15
    println!("Running multiplier service");
    println!("Multiplier: {}", service_mul.run(5)); // 50
}

#[cfg(test)]
mod tests {
    use crate::Calculator;
    use crate::MathService;

    struct MockCalculator {
        result: i32,
    }

    impl Calculator for MockCalculator {
        fn calculate(&self, _input: i32) -> i32 {
            self.result
        }
    }

    #[test]
    fn test_service_with_mock_success() {
        let mock = MockCalculator { result: 42 };
        let service = MathService::new(mock);


        let output = service.run(123); // Input dosen't matter, because Mock fixes 42
        assert_eq!(output, 42);
    }
}
