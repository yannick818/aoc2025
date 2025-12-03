struct Dial {
    position: usize,
}

impl Default for Dial {
    fn default() -> Self {
        Dial { position: 50 }
    }
}

impl Dial {
    fn rotate(&mut self, rotation: &Rotation) {
        self.position = (self.position as isize + rotation.0).rem_euclid(100) as usize;
    }

    fn is_zero(&self) -> bool {
        self.position == 0
    }
}

struct Rotation(isize);

struct Instruction {
    rotations: Vec<Rotation>,
}

impl Instruction {
    fn parse(input: &str) -> Self {
        let rotations = input
            .lines()
            .map(|line| {
                let (dir, value) = line.split_at(1);
                let magnitude: isize = value.parse().unwrap();
                match dir {
                    "L" => Rotation(-(magnitude)),
                    "R" => Rotation(magnitude),
                    _ => panic!("Invalid direction"),
                }
            })
            .collect();
        Instruction { rotations }
    }
}


pub fn part_one(input: &str) -> usize {
    let mut dial = Dial::default();
    let rotations = Instruction::parse(input);
    let mut zeros = 0;
    for rotation in rotations.rotations.iter() {
        dial.rotate(rotation);
        if dial.is_zero() {
            zeros += 1;
        }
    }
    zeros
}

pub fn part_two(input: &str) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn test_part_one() {
        let result = part_one(INPUT);
        assert_eq!(result, 3);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(INPUT);
        assert_eq!(result, 0);
    }
}