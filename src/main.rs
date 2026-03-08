use std::io;

fn main() {
    println!("====== BMI Calculator ======");
    let mut height=String::new();
    let mut weight=String::new();
    while height.trim().is_empty() || weight.trim().is_empty()  {
        println!("Enter the height (m) : ");
        io::stdin().read_line(&mut height).expect("Enter valid height");
        if(height.trim().len()<=0){
            println!("Enter a valid height");
            continue;
        }
        println!("Enter the weight (kg) : ");
        io::stdin().read_line(&mut weight).expect("Enter valid weight");
        if(weight.trim().len()<=0){
            println!("Enter a valid weight");
        }
    }
    let height:f64 = height.trim().parse().expect("Not a number");
    let weight:f64 = weight.trim().parse().expect("Not a number");

    let bmi =weight / (height*height);

    println!("Your BMI is {:.2}",bmi);
}
