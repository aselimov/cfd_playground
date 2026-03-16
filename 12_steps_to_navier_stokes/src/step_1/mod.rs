pub struct Step1Config {
    pub c: f64,
    pub dt: f64,
    pub dx: f64,
    pub u0: Vec<f64>,
    pub timesteps: usize,
}

/// Take a single timestep and calculate the updated u.
/// NOTE: Our BC fixes u(x=0, t) = u(x=0, t=0) for simplicity.
fn step(us: &[f64], dt: f64, dx: f64, c: f64) -> Vec<f64> {
    us.iter()
        .enumerate()
        .map(|(i, u)| -> f64 {
            if i > 0 {
                u - (dt / dx) * c * (u - us[i - 1])
            } else {
                *u
            }
        })
        .collect()
}

pub fn one_dim_solver(config: Step1Config) -> Vec<Vec<f64>> {
    let mut uss: Vec<Vec<f64>> = vec![config.u0.clone()];

    for iter in 1..config.timesteps + 1 {
        uss.push(step(&uss[iter - 1], config.dt, config.dx, config.c));
        println!("i = {iter}: {:?}", uss[iter])
    }

    uss
}

#[cfg(test)]
mod test {
    use crate::step_1::{Step1Config, one_dim_solver, step};

    #[test]
    fn test_step() {
        let new_us = step(&[1.0, 2.0, 1.0], 0.5, 2.0, 1.0);

        let correct_us = [1.0, 1.75, 1.25];
        for (i, (sol, correct)) in new_us.iter().zip(correct_us).enumerate() {
            println!("i={i} sol={sol} corect={correct}");
            assert!(f64::abs(sol - correct) < 1e-12);
        }
    }

    #[test]
    pub fn test_tophat_sim() {
        let baseline = [0.0; 5];
        let top = [1.0; 5];
        let config = Step1Config {
            c: 3.0,
            dt: 0.25,
            dx: 10.0,
            u0: [&baseline[..], &top[..], &baseline[..]].concat(),
            timesteps: 1,
        };

        let uss = one_dim_solver(config);

        let correct_solution = [
            &baseline[..],
            &[0.925, 1.0, 1.0, 1.0, 1.0, 0.075, 0.0, 0.0, 0.0, 0.0],
        ]
        .concat();

        for (i, (sol, correct)) in uss[1].iter().zip(correct_solution).enumerate() {
            println!("{i}, {sol}, {correct}");
            assert!((sol - correct).abs() < 1e-12);
        }
    }
}
