use poloto::prelude::*;
use std::fs::File;
use std::io::Write;

pub fn plot_vectors(
    data: &[Vec<f64>],
    labels: Option<&[&str]>,
    file_name: &str,
) -> std::io::Result<()> {
    let plots: Vec<_> = data
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let label = labels
                .and_then(|l| l.get(i).copied())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Vector {}", i + 1));
            poloto::build::plot(label).line(v.iter().enumerate().map(|(x, &y)| [x as f64, y]))
        })
        .collect();

    // 2. Pass the Vec directly — Vec<impl PlotIterator> implements PlotIterator.
    let plotter =
        poloto::frame_build()
            .data(plots)
            .build_and_label(("Data Comparison", "Index", "Value"));

    // 3. Render and save
    let content = plotter
        .append_to(poloto::header().light_theme())
        .render_string()
        .unwrap();

    let mut file = File::create(file_name)?;
    write!(file, "{}", content)?;

    Ok(())
}
