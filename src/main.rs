use num_complex::Complex32;

pub const BITS_PER_SYMBOL: usize = 4;
pub const CONSTELLATION_SIZE: usize = 16;
pub const UNIT_POWER_SCALE: f32 = 0.316_227_77;
pub type Constellation = [Complex32; CONSTELLATION_SIZE];

fn gray_level(b0: u8, b1: u8) -> f32
{
    match (b0, b1)
    {
        (0, 0) => -3.0,
        (0, 1) => -1.0,
        (1, 1) =>  1.0,
        _ => 3.0,
    }
}

pub fn map_symbol(bits: [u8; BITS_PER_SYMBOL]) -> Complex32
{
    Complex32::new(gray_level(bits[0], bits[1]), gray_level(bits[2], bits[3])) * UNIT_POWER_SCALE
}

fn generate_constellation() -> Constellation
{
    let mut constellation = [
        Complex32::new(0.0, 0.0);
        CONSTELLATION_SIZE
    ];

    for symbol_index in 0u8..16
    {
        let bits: [u8; BITS_PER_SYMBOL] =
            std::array::from_fn(|position|
            {
                (symbol_index >> (3 - position)) & 1
            });

        constellation[symbol_index as usize] = map_symbol(bits);
    }

    constellation
}

fn write_constellation_svg(
    constellation: &Constellation,
) -> std::io::Result<()>
{
    let mut svg = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg"
             width="400" height="400" viewBox="0 0 400 400">
        <rect width="400" height="400" fill="white"/>
        <line x1="30" y1="200" x2="370" y2="200"
              stroke="black" stroke-width="1"/>
        <line x1="200" y1="30" x2="200" y2="370"
              stroke="black" stroke-width="1"/>
        <text x="375" y="195" font-size="14">I</text>
        <text x="210" y="25" font-size="14">Q</text>
    "#,
    );


    for (symbol_index, point) in constellation.iter().enumerate()
    {
        let x = 200.0 + point.re * 150.0;
        let y = 200.0 - point.im * 150.0;

        svg.push_str(&format!(
            r##"<circle cx="{x:.1}" cy="{y:.1}" r="6" fill="#2878b8"/>"##
        ));

        let bits = format!("{symbol_index:04b}");

        svg.push_str(&format!(
            r#"<text x="{:.1}" y="{:.1}"
                font-size="12" fill="black">{}</text>"#,
            x + 9.0,
            y - 9.0,
            bits
        ));
    }

    svg.push_str("</svg>");

    std::fs::write("constellation.svg", svg)
}


fn main()
{
    let constellation = generate_constellation();

    write_constellation_svg(&constellation)
        .expect("Failed to write SVG file");

    println!("Created constellation.svg");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constellation_size() {
        let constellation = generate_constellation();
        assert_eq!(constellation.len(), 16);
    }

    #[test]
    fn test_unique_i_levels() {
        let constellation = generate_constellation();

        let mut i_levels: Vec<f32> = Vec::new();

        for point in constellation {
            if !i_levels.contains(&point.re) {
                i_levels.push(point.re);
            }
        }

        assert_eq!(i_levels.len(), 4);
    }

    #[test]
    fn test_unique_q_levels() {
        let constellation = generate_constellation();

        let mut q_levels: Vec<f32> = Vec::new();

        for point in constellation {
            if !q_levels.contains(&point.im) {
                q_levels.push(point.im);
            }
        }

        assert_eq!(q_levels.len(), 4);
    }

    #[test]
    fn test_average_power() {
        let constellation = generate_constellation();

        let average_power: f32 = constellation
            .iter()
            .map(|point| point.norm_sqr())
            .sum::<f32>()
            / constellation.len() as f32;

        assert!((average_power - 1.0).abs() < 0.0001);
    }
}