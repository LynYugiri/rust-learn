use std::io;
use std::cmp::Ordering;

use rand::prelude::*;

fn main() {
    let sec_number = rand::rng().random_range( 1..=100 );
    loop {
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("哦不，读取失败了喵！");
        let guess: u32 = match guess.trim().parse() { 
            Ok(应该是杂鱼数字) => { 
                println!("你的数字是：{应该是杂鱼数字} 拿好了哦");
                应该是杂鱼数字
            }
            Err(_) => {
                println!("笨蛋！这种东西可不是数字啦！回去重填喵！");
                continue;
            }
        };

        match guess.cmp(&sec_number) {
            Ordering::Less => println!("杂鱼喵～小不点喵～牙签喵～杂鱼杂鱼～♥️"),
            Ordering::Greater => println!("唔诶～好大♥️"),
            Ordering::Equal => { 
                println!("刚好喵～♥️");
                break;
            },
        }
    }
}
