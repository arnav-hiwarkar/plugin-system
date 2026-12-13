use crate::{Error, Result};
use std::{cell::RefCell, ops::Range};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit(f32);

impl Unit {
    pub const HALF: Self = Self(0.5);
    pub fn new(value: f32) -> Result<Self> {
        if (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(Error::InvalidInput)
        }
    }
    pub fn get(self) -> f32 {
        self.0
    }
}

pub trait Params: Default {
    const LANES: &'static [&'static str];
}
impl Params for () {
    const LANES: &'static [&'static str] = &[];
}

pub trait RasterEffect {
    type Params: Params;
    fn plan(p: &Self::Params, source: Image, g: &Graph) -> Result<Image>;
}

pub trait RasterKernel {
    type Params: Params;
    fn run(p: &Self::Params, tile: Tile<'_>) -> Result<()>;
}

pub type Pixel = [f32; 4];
pub type Window = [Pixel; 9];

#[derive(Clone, Copy)]
pub struct Plane(usize);
#[derive(Clone, Copy)]
pub struct Image([Plane; 4]);

#[derive(Clone, Copy)]
enum Op {
    Input(usize),
    Constant(f32),
    Binary(Binary, Plane, Plane),
    Sum3(Plane),
}

#[derive(Clone, Copy)]
pub enum Binary {
    Add,
    Subtract,
    Multiply,
    Divide,
    Max,
    Min,
}

impl Binary {
    fn eval(self, a: f32, b: f32) -> f32 {
        match self {
            Self::Add => a + b,
            Self::Subtract => a - b,
            Self::Multiply => a * b,
            Self::Divide => {
                if b == 0.0 {
                    0.0
                } else {
                    a / b
                }
            }
            Self::Max => a.max(b),
            Self::Min => a.min(b),
        }
    }
}

pub struct Graph(RefCell<Vec<Op>>);

impl Graph {
    fn emit(&self, op: Op) -> Result<Plane> {
        let mut ops = self.0.borrow_mut();
        if ops.len() >= 512 {
            return Err(Error::TooLarge);
        }
        let id = Plane(ops.len());
        ops.push(op);
        Ok(id)
    }

    pub fn channels(&self, image: Image) -> [Plane; 4] {
        image.0
    }
    pub fn pack(&self, channels: [Plane; 4]) -> Image {
        Image(channels)
    }
    pub fn constant(&self, k: f32) -> Result<Plane> {
        if !k.is_finite() {
            return Err(Error::InvalidInput);
        }
        self.emit(Op::Constant(k))
    }
    pub fn arithmetic(&self, op: Binary, a: Plane, b: Plane) -> Result<Plane> {
        self.emit(Op::Binary(op, a, b))
    }
    pub fn sum3(&self, a: Plane) -> Result<Plane> {
        self.emit(Op::Sum3(a))
    }

    fn evaluate(self, output: Image, window: &Window) -> Result<Pixel> {
        let mut values: Vec<([f32; 9], bool)> = Vec::new();
        for op in self.0.into_inner() {
            let read = |plane: Plane| values.get(plane.0).copied().ok_or(Error::BadOutput);
            let (v, halo) = match op {
                Op::Input(c) => (window.map(|pixel| pixel[c]), false),
                Op::Constant(k) => ([k; 9], false),
                Op::Binary(op, a, b) => {
                    let (x, h) = read(a)?;
                    let (y, j) = read(b)?;
                    (std::array::from_fn(|i| op.eval(x[i], y[i])), h || j)
                }
                Op::Sum3(a) => {
                    let (x, has_halo) = read(a)?;
                    if has_halo {
                        return Err(Error::BadOutput);
                    }
                    ([x.into_iter().sum(); 9], true)
                }
            };
            if !v.iter().all(|x| x.is_finite()) {
                return Err(Error::BadOutput);
            }
            values.push((v, halo));
        }
        let mut pixel = [0.0; 4];
        for (dst, src) in pixel.iter_mut().zip(output.0) {
            *dst = values.get(src.0).ok_or(Error::BadOutput)?.0[4];
        }
        Ok(pixel)
    }
}

fn valid(pixel: &Pixel) -> bool {
    pixel.iter().all(|v| v.is_finite())
        && (0.0..=1.0).contains(&pixel[3])
        && (pixel[3] != 0.0 || pixel[..3] == [0.0; 3])
}
fn sample(window: &Window, execute: impl FnOnce() -> Result<Pixel>) -> Result<Pixel> {
    if !window.iter().all(valid) {
        return Err(Error::InvalidInput);
    }
    let result = execute()?;
    if !valid(&result) {
        return Err(Error::BadOutput);
    }
    Ok(result)
}

pub fn plan_sample<E: RasterEffect>(p: &E::Params, window: &Window) -> Result<Pixel> {
    sample(window, || {
        let graph = Graph(RefCell::new((0..4).map(Op::Input).collect()));
        let source = Image(std::array::from_fn(Plane));
        let image = E::plan(p, source, &graph)?;
        graph.evaluate(image, window)
    })
}
pub fn kernel_sample<E: RasterKernel>(p: &E::Params, window: &Window) -> Result<Pixel> {
    let mut output = [[0.0; 4]; 1];
    kernel_tile::<E>(p, window, 1, &mut output)?;
    Ok(output[0])
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Boundary,
    Cut,
}

#[derive(Clone, Copy)]
pub struct Paragraph<'a> {
    pub(crate) text: &'a str,
    pub(crate) left: Edge,
    pub(crate) right: Edge,
}

impl<'a> Paragraph<'a> {
    pub fn text(self) -> &'a str {
        self.text
    }
    pub fn edges(self) -> (Edge, Edge) {
        (self.left, self.right)
    }
    pub fn anchor(self, range: Range<usize>) -> Result<Anchor> {
        if range.is_empty() || self.text.get(range.clone()).is_none() {
            return Err(Error::InvalidInput);
        }
        Ok(Anchor(range))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Anchor(pub(crate) Range<usize>);
impl Anchor {
    pub fn bytes(&self) -> Range<usize> {
        self.0.clone()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Replace {
    pub at: Anchor,
    pub with: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    pub evidence: Anchor,
    pub rule: &'static str,
    pub message_key: &'static str,
    pub fix: Replace,
}

pub trait TextChecker {
    type Params: Params;
    fn check(params: &Self::Params, paragraph: Paragraph<'_>) -> Result<Vec<Finding>>;
}

pub struct Tile<'a> {
    input_with_halo: &'a [Pixel],
    width: usize,
    output: &'a mut [Pixel],
}

pub fn kernel_tile<E: RasterKernel>(
    p: &E::Params,
    input_with_halo: &[Pixel],
    width: usize,
    output: &mut [Pixel],
) -> Result<()> {
    if width == 0 || output.is_empty() || !output.len().is_multiple_of(width) {
        return Err(Error::InvalidInput);
    }
    let height = output.len() / width;
    let extent = width
        .checked_add(2)
        .zip(height.checked_add(2))
        .and_then(|(x, y)| x.checked_mul(y));
    if extent != Some(input_with_halo.len()) || !input_with_halo.iter().all(valid) {
        return Err(Error::InvalidInput);
    }
    output.fill([f32::NAN; 4]);
    E::run(
        p,
        Tile {
            input_with_halo,
            width,
            output,
        },
    )?;
    if !output.iter().all(valid) {
        return Err(Error::BadOutput);
    }
    Ok(())
}
impl<'a> Tile<'a> {
    pub fn into_parts(self) -> (usize, &'a [Pixel], &'a mut [Pixel]) {
        (self.width, self.input_with_halo, self.output)
    }
}
