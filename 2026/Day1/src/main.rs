use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn read_numbers<P: AsRef<Path>>(path: P) -> io::Result<Vec<i32>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut numbers = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let n = trimmed
            .parse::<i32>()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        numbers.push(n);
    }

    Ok(numbers)
}

fn p1(input: &Vec<i32>) -> (i32, i32) {
    let mut res: Vec<(&i32, i32)> = Vec::new();

    for (_i, num) in input.iter().enumerate() {
        let mut exists = false;
        for (_j, num2) in res.iter_mut().enumerate() {
            if num == num2.0 {
                exists = true;
                break;
            }
        }
        if !exists {
            res.push((num, 0));
        }
    }

    for (_index, numb) in input.iter().enumerate() {
        for (_j, asdf) in res.iter_mut().enumerate() {
            if numb == asdf.0 {
                asdf.1 = asdf.1 + 1;
            }
        }
    }

    res.sort_by(|x, y| y.1.cmp(&x.1));

    let res_1 = res[0].0 * res[1].0 * res[2].0;

    res.sort_by(|x, y| x.1.cmp(&y.1));

    let res_2 = res[0].0 * res[1].0 * res[2].0;

    return (res_1, res_2);
}

fn main() -> io::Result<()> {
    let numbers = read_numbers("input.txt")?;
    /*println!("{:?}", numbers);*/

    let res = p1(&numbers);

    println!("{}", res.0);
    println!("{}", res.1);

    Ok(())
}
