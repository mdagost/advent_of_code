use anyhow::anyhow;
use anyhow::{Context, Result};
use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Debug)]
enum Direction {
    Left,
    Right
}

impl TryFrom<char> for Direction {
    type Error = anyhow::Error;

    fn try_from(c: char) -> Result<Self> {
        match c {
            'L' => Ok(Direction::Left),
            'R' => Ok(Direction::Right),
            other => Err(anyhow!("invalid direction: {other:?}")),
        }
    }
}

#[derive(Debug)]
struct Rotation {
    dir:  Direction,
    dist: i16
}

#[aoc_generator(day1)]
fn input_generator(input: &str) -> Result<Vec<Rotation>> {
    input.lines()
	.map(|line| {
	    let (dir_str, dist_str) = line.split_at(1);
	    let dir  = Direction::try_from(
		dir_str
		.chars()
		.next()
		.context("empty direction")?
	    )?;
	    let dist = dist_str.parse()?;
	    Ok(Rotation{ dir, dist })
	})
	.collect()
}

#[aoc(day1, part1)]
fn part1(input: &Vec<Rotation>) -> i16 {
    let mut pos: i16 = 50;
    let mut zeroes: i16 = 0;

    for rot in input {
	//println!("{:?}", pos); 
	//println!("{:?}", rot);
	match rot.dir {
	    Direction::Left => {
		pos = (pos - rot.dist).rem_euclid(100);
	    },
	    Direction::Right => {
		pos = (pos + rot.dist).rem_euclid(100);
	    }
	}
	
	if pos == 0 {
	    zeroes += 1;
	}
    }
    
    zeroes
}

#[cfg(test)]
mod tests {
    use super::{Rotation};

    #[test]
    fn sample1() {
	assert!(true);
    }

}
