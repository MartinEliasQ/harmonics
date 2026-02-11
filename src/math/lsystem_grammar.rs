use rand::Rng;

#[derive(Clone)]
pub struct Rule {
    pub from: char,
    pub to: Vec<(String, f64)>, // (replacement, probability)
}

impl Rule {
    /// Deterministic rule
    pub fn new(from: char, to: &str) -> Self {
        Self {
            from,
            to: vec![(to.to_string(), 1.0)],
        }
    }

    /// Stochastic rule with multiple alternatives
    pub fn stochastic(from: char, alternatives: Vec<(&str, f64)>) -> Self {
        Self {
            from,
            to: alternatives
                .into_iter()
                .map(|(s, p)| (s.to_string(), p))
                .collect(),
        }
    }

    pub fn apply(&self, rng: &mut impl Rng) -> &str {
        if self.to.len() == 1 {
            return &self.to[0].0;
        }
        let total: f64 = self.to.iter().map(|(_, p)| p).sum();
        let mut roll = rng.gen::<f64>() * total;
        for (replacement, prob) in &self.to {
            roll -= prob;
            if roll <= 0.0 {
                return replacement;
            }
        }
        &self.to.last().unwrap().0
    }
}

pub struct LSystem {
    pub axiom: String,
    pub rules: Vec<Rule>,
}

impl LSystem {
    pub fn new(axiom: &str, rules: Vec<Rule>) -> Self {
        Self {
            axiom: axiom.to_string(),
            rules,
        }
    }

    /// Apply rules n times to produce the final string
    pub fn generate(&self, iterations: usize, rng: &mut impl Rng) -> String {
        let mut current = self.axiom.clone();
        for _ in 0..iterations {
            let mut next = String::with_capacity(current.len() * 2);
            for ch in current.chars() {
                if let Some(rule) = self.rules.iter().find(|r| r.from == ch) {
                    next.push_str(rule.apply(rng));
                } else {
                    next.push(ch);
                }
            }
            current = next;
        }
        current
    }

    // --- Tree presets ---

    pub fn binary_tree() -> Self {
        Self::new("0", vec![Rule::new('1', "11"), Rule::new('0', "1[0]0")])
    }

    pub fn bush() -> Self {
        Self::new("F", vec![Rule::new('F', "FF+[+F-F-F]-[-F+F+F]")])
    }

    pub fn stochastic_tree() -> Self {
        Self::new(
            "X",
            vec![
                Rule::stochastic(
                    'X',
                    vec![("F[+X][-X]FX", 0.4), ("F[+X]FX", 0.3), ("F[-X]FX", 0.3)],
                ),
                Rule::new('F', "FF"),
            ],
        )
    }

    pub fn fern() -> Self {
        Self::new(
            "X",
            vec![Rule::new('X', "F+[[X]-X]-F[-FX]+X"), Rule::new('F', "FF")],
        )
    }
}

/// Turtle graphics interpreter for L-system strings
pub struct Segment {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub depth: usize,
}

pub fn interpret_lsystem(
    instructions: &str,
    start_x: f64,
    start_y: f64,
    start_angle: f64,
    step_length: f64,
    angle_delta: f64,
) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut x = start_x;
    let mut y = start_y;
    let mut angle = start_angle;
    let mut stack: Vec<(f64, f64, f64, usize)> = Vec::new();
    let mut depth: usize = 0;

    for ch in instructions.chars() {
        match ch {
            'F' | '0' | '1' => {
                let nx = x + angle.cos() * step_length;
                let ny = y + angle.sin() * step_length;
                segments.push(Segment {
                    x0: x,
                    y0: y,
                    x1: nx,
                    y1: ny,
                    depth,
                });
                x = nx;
                y = ny;
            }
            '+' => angle += angle_delta,
            '-' => angle -= angle_delta,
            '[' => {
                stack.push((x, y, angle, depth));
                depth += 1;
            }
            ']' => {
                if let Some((sx, sy, sa, sd)) = stack.pop() {
                    x = sx;
                    y = sy;
                    angle = sa;
                    depth = sd;
                }
            }
            _ => {} // ignore other chars like 'X'
        }
    }

    segments
}
