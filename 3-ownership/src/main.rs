fn main() {
    let mut s = String::from("Meow!");  // 从内存中的字符串创建一个可变的堆， s 类型带有指向该堆的指针
    let s1 = &mut s;
    print!("{s1}");
    // s1 在下面不会再用到，所以下面这行合法
    let s2 = &mut s;
    print!("{s2}");

    // let mut _s = s;          // 此处会发生所有权转移，所有权属于 _s 
    // print!("{s}{_s}");       // 导致这里会报错，相当于值被 std::move 了
    let mut _s = s.clone();     // 使用 clone ，复制了内容，不会发生所有权转移
    println!("{s}{_s}");

    let m = String::from("This is a cute Lilina");
    let mut v_int :Vec<usize> = Vec::new();
    let mut v_str :Vec<&str> = Vec::new();
    for ( i ,&item ) in m.as_bytes().iter().enumerate() {
        if item == b' ' {
            v_int.push(i);
        }
    }
    let len = v_int.len();
    for i in 0..len {
        if i == 0 {
            v_str.push(&m[0..v_int[i]]);
            continue;
        }
        v_str.push(&m[v_int[i-1]+1..v_int[i]]);
    }
    v_str.push(&m[v_int[len - 1] + 1..]);
    println!("{:?}",v_str)
}
