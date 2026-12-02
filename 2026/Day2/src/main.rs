use std::fs;
use std::fs::exists;
use std::io;
use std::path::Path;

fn read_chars<P: AsRef<Path>>(path: P) -> io::Result<Vec<char>> {
    let contents = fs::read_to_string(path)?;
    Ok(contents.trim().chars().collect())
}

fn contains(list: &Vec<(char, i32)>, item: char) -> bool{
    let mut exists = false;
    for i in list{
        if i.0 == item{
            exists = true;
            break;
        }
    }
    return exists;
}

fn main() -> io::Result<()> {
    let data = read_chars("test.txt").unwrap();

    let base = [('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)];

    let mut steps: i32 = 0;

    let mut curr: i32 = 0;

    for (_index, n) in data.iter().enumerate() {
        let mut base_index: i32 = 0;
        for (_j, m) in base.iter().enumerate() {
            if m.0 == n.clone() {
                base_index = m.1;
                break;
            }
        }
        let calc: i32 = base_index - curr;
        if calc < 1 {
            steps += calc + 6;
        } else {
            steps += calc;
        }

        curr = base_index;
    }

    println!("{}", steps);

    let asdf = ['r', 'y', 'b', 'r', 'y', 'b'];

    let mut p2: Vec<(char, i32)> = Vec::new(); // order of steps, and their values
    let mut curr = asdf[0];
    let mut curr_index: usize = 0;
    let mut curr_value= 6;

    for i in asdf.iter().enumerate() {
        for j in base.iter().enumerate(){
            if j.1.0 == curr{
                if curr_index == 0 {
                    curr_index = 5;
                }
                else {
                    curr_index -= 1;
                }

                curr = j.1.0;
                curr_value -= 1;

                if !contains(&p2, j.1.0){
                    p2.push((j.1.0, curr_value));
                    break;
                }
            }
        }
    }

    let mut steps_2 = 0;

    println!("{:?}", p2);

    Ok(())
}
