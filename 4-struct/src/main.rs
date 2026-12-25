use std::fmt;
#[derive(Debug)]
struct Catgirl {
    name: String,
    age: u32,
    pregn: bool,
}
impl Catgirl {
    fn impregn(&mut self) {
        self.pregn = true;
    }
}
impl fmt::Display for Catgirl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f, 
            "这是一只可爱的猫娘～\n \
             她的名字是：{} \n \
             年龄：{} ",
             self.name,
             self.age);
        if self.age <= 14 {
            writeln!(f,"诶呀，是只小萝莉呢");
                if self.pregn {
                    writeln!(f,"あら？这么小就被玷污惹诶～侵犯你的人真坏呢～\n \
                              还是说.....你是个涩女孩？嘿嘿～");
                } else {
                    writeln!(f,"清纯喵～好想侵犯你～");
                }
        } else {
            writeln!(f,"杂鱼大叔～杂鱼杂鱼♥️");
                if self.pregn {
                    writeln!(f,"真是恶心的大叔呢～");
                } else {
                    writeln!(f,"杂鱼杂鱼～这么大年纪了～还是处呢～");
                }
        }
        Ok(())
    }
}
fn main() {
    let mut Lilina = Catgirl {
        name: String::from("Lilina"),
        age: 14,
        pregn: false,
    };
    println!("{Lilina:#?}");
    println!("{Lilina}");
    Lilina.impregn();
    println!("{Lilina}");
}
