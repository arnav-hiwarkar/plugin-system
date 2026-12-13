use crate::author::*;
use crate::{Error, Result};

pub struct Strength(pub Unit);
impl Default for Strength {
    fn default() -> Self {
        Self(Unit::HALF)
    }
}
impl Params for Strength {
    const LANES: &'static [&'static str] = &["strength"];
}

pub struct Glow;
impl RasterEffect for Glow {
    type Params = Strength;
    fn plan(p: &Strength, source: Image, g: &Graph) -> Result<Image> {
        use Binary::*;
        let zero = g.constant(0.0)?;
        let one = g.constant(1.0)?;
        let gain = g.constant(p.0.get())?;
        let nine = g.constant(9.0)?;
        let mut out = g.channels(source);
        let mut peak = zero;
        for channel in &mut out[..3] {
            let excess = g.arithmetic(Max, g.arithmetic(Subtract, *channel, one)?, zero)?;
            let added =
                g.arithmetic(Divide, g.arithmetic(Multiply, g.sum3(excess)?, gain)?, nine)?;
            *channel = g.arithmetic(Add, *channel, added)?;
            peak = g.arithmetic(Max, peak, added)?;
        }
        let clear = g.arithmetic(Subtract, one, out[3])?;
        let cover = g.arithmetic(Multiply, clear, g.arithmetic(Min, peak, one)?)?;
        out[3] = g.arithmetic(Add, out[3], cover)?;
        Ok(g.pack(out))
    }
}

pub struct CustomGlow;
impl RasterKernel for CustomGlow {
    type Params = Strength;
    fn run(p: &Strength, tile: Tile<'_>) -> Result<()> {
        let (width, input, output) = tile.into_parts();
        let stride = width + 2;
        for (i, out) in output.iter_mut().enumerate() {
            let corner = i / width * stride + i % width;
            let window: Window = std::array::from_fn(|k| input[corner + k / 3 * stride + k % 3]);
            *out = window[4];
            let mut peak = 0.0_f32;
            for c in 0..3 {
                let sum: f32 = window.iter().map(|pixel| (pixel[c] - 1.0).max(0.0)).sum();
                let added = p.0.get() * sum / 9.0;
                out[c] += added;
                peak = peak.max(added);
            }
            out[3] += (1.0 - out[3]) * peak.clamp(0.0, 1.0);
        }
        Ok(())
    }
}

pub struct DoubledWords;
impl TextChecker for DoubledWords {
    type Params = ();
    fn check(_: &(), para: Paragraph<'_>) -> Result<Vec<Finding>> {
        let mut findings = Vec::new();
        let (left, right) = para.edges();
        let mut previous: Option<(usize, &str)> = None;
        let mut start = 0;
        for piece in para.text().split_inclusive(char::is_whitespace) {
            let word = piece.trim_end();
            let end = start + word.len();
            if let Some((begin, last)) = previous
                && (begin > 0 || left == Edge::Boundary)
                && (end < para.text().len() || right == Edge::Boundary)
                && word.chars().count() > 1
                && word.eq_ignore_ascii_case(last)
            {
                if findings.len() == 128 {
                    return Err(Error::TooLarge);
                }
                findings.push(Finding {
                    evidence: para.anchor(begin..end)?,
                    rule: "doubled-word",
                    message_key: "doubled.message",
                    fix: Replace {
                        at: para.anchor(begin + last.len()..end)?,
                        with: String::new(),
                    },
                });
            }
            previous = (piece.ends_with(' ')
                && !word.is_empty()
                && word.chars().all(char::is_alphanumeric))
            .then_some((start, word));
            start += piece.len();
        }
        Ok(findings)
    }
}
