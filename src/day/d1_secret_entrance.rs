const DIAL_COUNT: isize = 100;

struct Dial {
    position: usize,
}

impl Default for Dial {
    fn default() -> Self {
        Dial { position: 50 }
    }
}

impl Dial {
    fn rotate(&mut self, rotation: &Rotation) -> usize {
        let mut full_rotations = rotation.0 / DIAL_COUNT;
        let last_rotation = rotation.0 % DIAL_COUNT;
        let new_pos = self.position as isize + last_rotation;
        if (new_pos <= 0 || new_pos >= DIAL_COUNT) && self.position != 0 {
            full_rotations += 1;
        }
        self.position = (self.position as isize + last_rotation).rem_euclid(DIAL_COUNT) as usize;
        full_rotations as usize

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
    let mut dial = Dial::default();
    let rotations = Instruction::parse(input);
    let mut zeros = 0;
    for rotation in rotations.rotations.iter() {
        zeros += dial.rotate(rotation);
    }
    zeros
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
        assert_eq!(result, 6);
    }

    #[test]
    fn test_rotation() {
        let mut dial = Dial::default();
        let zeros = dial.rotate(&Rotation(1000));
        assert_eq!(zeros, 10);
        let zeros = dial.rotate(&Rotation(-50));
        assert_eq!(zeros, 1);
        let zeros = dial.rotate(&Rotation(100));
        assert_eq!(zeros, 1);
    }
}