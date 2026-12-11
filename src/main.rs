use std::convert::From;
use std::fmt;

fn main() {
    //type annotated variables
    let is_a_developer: bool = true;
    let mut int32_num: i32 = 21321;
    int32_num = 2142;
    let mut my_tuple = (true, 1);
    println!("Loggging of the my tuple: {:?}", my_tuple);
    print!("After mutating the tuple");
    my_tuple = (false, 0);
    println!("Result: {:?}", my_tuple);

    //working for making of short circuiting
    println!("true and flase is {}", false && false);
    println!("true or false is {}", false || true);
    println!("no true is {}", !true);

    let salary_increement = Salary::from(60000);

    println!("final output of the salary: {:?}", salary_increement);

    let circle = Cirlcle { radius: 7 };
    println!("{}", circle.to_string());
}

#[derive(Debug)]
struct Salary {
    value: i64,
}

impl From<i64> for Salary {
    fn from(item: i64) -> Self {
        println!("Increment by 10000");

        let increment = item + 10000;
        Salary { value: increment }
    }
}

//concept of converting into our own stringify

struct Cirlcle {
    radius: i32,
}

impl fmt::Display for Cirlcle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "circle of radius is {}", self.radius)
    }
}
