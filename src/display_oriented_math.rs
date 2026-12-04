use crate::prelude::*;
use std::{
    // f32::consts::{PI, TAU},
    ops::*,
};

#[derive(Clone)]
pub enum Num {
    Num(f32),
    pi,
    negpi,
    tau,
    negtau,
    inf,
    neginf,
    nan,
    negnan,
    Hex(String),
    NegHex(String),
}
impl Default for Num {
    fn default() -> Self {
        Self::Num(0.)
    }
}
impl Num {
    pub fn f(self) -> f32 {
        self.into()
    }
}

impl From<Num> for f32 {
    fn from(val: Num) -> f32 {
        (&val).into()
    }
}

impl From<&Num> for f32 {
    fn from(val: &Num) -> f32 {
        match val {
            Num::Num(val) => *val,
            Num::pi => std::f32::consts::PI,
            Num::negpi => -std::f32::consts::PI,
            Num::tau => std::f32::consts::TAU,
            Num::negtau => -std::f32::consts::TAU,
            Num::inf => f32::INFINITY,
            Num::neginf => f32::NEG_INFINITY,
            Num::nan => f32::NAN,
            Num::negnan => -f32::NAN,
            Num::Hex(val) => u32::from_str_radix(val, 16).unwrap() as f32,
            Num::NegHex(val) => -(u32::from_str_radix(val, 16).unwrap() as f32),
        }
    }
}
impl Neg for Num {
    type Output = Num;
    fn neg(self) -> Self::Output {
        match self {
            Num::Num(val) => Num::Num(-val),
            Num::pi => Num::negpi,
            Num::negpi => Num::pi,
            Num::tau => Num::negtau,
            Num::negtau => Num::tau,
            Num::inf => Num::neginf,
            Num::neginf => Num::inf,
            Num::nan => Num::negnan,
            Num::negnan => Num::nan,
            Num::Hex(val) => Num::NegHex(val),
            Num::NegHex(val) => Num::Hex(val),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Opr {
    Mul,
    Div,
}

impl Opr {
    pub fn apply(self, lhs: impl Into<f32>, rhs: impl Into<f32>) -> f32 {
        match self {
            Opr::Mul => lhs.into() * rhs.into(),
            Opr::Div => lhs.into() / rhs.into(),
        }
    }

    pub fn flip(self) -> Self {
        match self {
            Opr::Mul => Opr::Div,
            Opr::Div => Opr::Mul,
        }
    }
}

pub fn flip(v: Vec<(Opr, Num)>) -> Vec<(Opr, Num)> {
    v.into_iter().map(|(opr, num)| (opr.flip(), num)).collect()
}

#[derive(Clone, Default)]
pub struct Don(pub Num, pub Vec<(Opr, Num)>);

pub fn don(x: impl Into<Num>) -> Don {
    Don(x.into(), Vec::new())
}

impl Don {
    pub fn f(self) -> f32 {
        self.into()
    }
}
impl Add<f32> for Don {
    type Output = Self;
    fn add(self, rhs: f32) -> Self {
        don(self.f() + rhs)
    }
}
impl Add<f32> for &Don {
    type Output = Don;
    fn add(self, rhs: f32) -> Self::Output {
        self.clone() + rhs
    }
}
impl Sub<f32> for Don {
    type Output = Self;
    fn sub(self, rhs: f32) -> Self {
        don(self.f() - rhs)
    }
}
impl Sub<f32> for &Don {
    type Output = Don;
    fn sub(self, rhs: f32) -> Self::Output {
        self.clone() - rhs
    }
}
impl Mul<f32> for Don {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Don(
            self.0,
            self.1
                .into_iter()
                .chain(once((Opr::Mul, Num::Num(rhs))))
                .collect(),
        )
    }
}
impl Mul<f32> for &Don {
    type Output = Don;
    fn mul(self, rhs: f32) -> Self::Output {
        self.clone() * rhs
    }
}
impl Div<f32> for Don {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Don(
            self.0,
            self.1
                .into_iter()
                .chain(once((Opr::Div, Num::Num(rhs))))
                .collect(),
        )
    }
}
impl Div<f32> for &Don {
    type Output = Don;
    fn div(self, rhs: f32) -> Self::Output {
        self.clone() / rhs
    }
}
impl Add<i32> for Don {
    type Output = Self;
    fn add(self, rhs: i32) -> Self {
        self + rhs as f32
    }
}
impl Add<i32> for &Don {
    type Output = Don;
    fn add(self, rhs: i32) -> Self::Output {
        self.clone() + rhs as f32
    }
}
impl Sub<i32> for Don {
    type Output = Self;
    fn sub(self, rhs: i32) -> Self {
        self - rhs as f32
    }
}
impl Sub<i32> for &Don {
    type Output = Don;
    fn sub(self, rhs: i32) -> Self::Output {
        self.clone() - rhs as f32
    }
}
impl Mul<i32> for Don {
    type Output = Self;
    fn mul(self, rhs: i32) -> Self {
        self * rhs as f32
    }
}
impl Mul<i32> for &Don {
    type Output = Don;
    fn mul(self, rhs: i32) -> Self::Output {
        self.clone() * rhs as f32
    }
}
impl Div<i32> for Don {
    type Output = Self;
    fn div(self, rhs: i32) -> Self {
        self / rhs as f32
    }
}
impl Div<i32> for &Don {
    type Output = Don;
    fn div(self, rhs: i32) -> Self::Output {
        self.clone() / rhs as f32
    }
}

impl From<Don> for f32 {
    fn from(val: Don) -> Self {
        val.1
            .iter()
            .fold(val.0.f(), |acc, (opr, num)| opr.apply(acc, num))
    }
}
impl Add for Don {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        don(self.f() + rhs.f())
    }
}
impl Add<&Don> for Don {
    type Output = Self;
    fn add(self, rhs: &Don) -> Self::Output {
        self + rhs.clone()
    }
}
impl Sub for Don {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        don(self.f() - rhs.f())
    }
}
impl Sub<&Don> for Don {
    type Output = Self;
    fn sub(self, rhs: &Don) -> Self::Output {
        self - rhs.clone()
    }
}
impl Mul for Don {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Don(
            self.0,
            self.1
                .into_iter()
                .chain(once((Opr::Mul, rhs.0)))
                .chain(rhs.1)
                .collect(),
        )
    }
}
impl Mul<&Don> for Don {
    type Output = Self;
    fn mul(self, rhs: &Don) -> Self::Output {
        self * rhs.clone()
    }
}
impl Div for Don {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Don(
            self.0,
            self.1
                .into_iter()
                .chain(once((Opr::Div, rhs.0)))
                .chain(flip(rhs.1))
                .collect(),
        )
    }
}
impl Div<&Don> for Don {
    type Output = Self;
    fn div(self, rhs: &Don) -> Self::Output {
        self / rhs.clone()
    }
}
impl Neg for Don {
    type Output = Don;
    fn neg(self) -> Self::Output {
        Don(-self.0, self.1)
    }
}
impl Neg for &Don {
    type Output = Don;
    fn neg(self) -> Self::Output {
        Don(-self.0.clone(), self.1.clone())
    }
}

#[derive(Default, Clone)]
pub struct Do2(pub Don, pub Don);
pub fn do2(x: f32, y: f32) -> Do2 {
    Do2(don(x), don(y))
}
impl Do2 {
    pub fn f(self) -> (f32, f32) {
        (self.0.into(), self.1.into())
    }
    pub fn flip_x(self) -> Self {
        Self(-self.0, self.1)
    }
    pub fn flip_y(self) -> Self {
        Self(self.0, -self.1)
    }
}
impl Add<f32> for Do2 {
    type Output = Self;
    fn add(self, rhs: f32) -> Self {
        Do2(self.0.add(rhs), self.1.add(rhs))
    }
}
impl Sub<f32> for Do2 {
    type Output = Self;
    fn sub(self, rhs: f32) -> Self {
        Do2(self.0.sub(rhs), self.1.sub(rhs))
    }
}
impl Mul<f32> for Do2 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Do2(self.0.mul(rhs), self.1.mul(rhs))
    }
}
impl Div<f32> for Do2 {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Do2(self.0.div(rhs), self.1.div(rhs))
    }
}
impl Add for Do2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Do2(self.0 + rhs.0, self.1 + rhs.1)
    }
}
impl Sub for Do2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Do2(self.0 - rhs.0, self.1 - rhs.1)
    }
}
impl Mul for Do2 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Do2(self.0 * rhs.0, self.1 * rhs.1)
    }
}
impl Div for Do2 {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Do2(self.0 / rhs.0, self.1 / rhs.1)
    }
}
impl Neg for Do2 {
    type Output = Do2;
    fn neg(self) -> Self::Output {
        Self(-self.0, -self.1)
    }
}
impl Neg for &Do2 {
    type Output = Do2;
    fn neg(self) -> Self::Output {
        Do2(-self.0.clone(), -self.1.clone())
    }
}

#[derive(Default, Clone)]
pub struct Do3(Don, Don, Don);
pub fn do3(x: f32, y: f32, z: f32) -> Do3 {
    Do3(don(x), don(y), don(z))
}
impl Do3 {
    pub fn f(self) -> (f32, f32, f32) {
        (self.0.into(), self.1.into(), self.2.into())
    }
    pub fn flip_x(self) -> Self {
        Self(-self.0, self.1, self.2)
    }
    pub fn flip_y(self) -> Self {
        Self(self.0, -self.1, self.2)
    }
    pub fn flip_z(self) -> Self {
        Self(self.0, self.1, -self.2)
    }
}
impl Add<f32> for Do3 {
    type Output = Self;
    fn add(self, rhs: f32) -> Self {
        Do3(self.0.add(rhs), self.1.add(rhs), self.2)
    }
}
impl Sub<f32> for Do3 {
    type Output = Self;
    fn sub(self, rhs: f32) -> Self {
        Do3(self.0.sub(rhs), self.1.sub(rhs), self.2)
    }
}
impl Mul<f32> for Do3 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Do3(self.0.mul(rhs), self.1.mul(rhs), self.2)
    }
}
impl Div<f32> for Do3 {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Do3(self.0.div(rhs), self.1.div(rhs), self.2)
    }
}
impl Add for Do3 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Do3(self.0 + rhs.0, self.1 + rhs.1, self.2 + rhs.2)
    }
}
impl Sub for Do3 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Do3(self.0 - rhs.0, self.1 - rhs.1, self.2 - rhs.2)
    }
}
impl Mul for Do3 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        Do3(self.0 * rhs.0, self.1 * rhs.1, self.2 * rhs.2)
    }
}
impl Div for Do3 {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        Do3(self.0 / rhs.0, self.1 / rhs.1, self.2 / rhs.2)
    }
}
impl Neg for Do3 {
    type Output = Do3;
    fn neg(self) -> Self::Output {
        Self(-self.0, -self.1, -self.2)
    }
}
impl Neg for &Do3 {
    type Output = Do3;
    fn neg(self) -> Self::Output {
        Do3(-self.0.clone(), -self.1.clone(), -self.2.clone())
    }
}

use std::fmt::*;
impl Display for Num {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f,
            "{}",
            match self {
                Num::Num(val) => format!("{:.5}", val)
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string(),
                Num::pi => "pi".to_string(),
                Num::negpi => "-pi".to_string(),
                Num::tau => "tau".to_string(),
                Num::negtau => "-tau".to_string(),
                Num::inf => "inf".to_string(),
                Num::neginf => "-inf".to_string(),
                Num::nan => "nan".to_string(),
                Num::negnan => "-nan".to_string(),
                Num::Hex(val) => format!("0x{}", val),
                Num::NegHex(val) => format!("-0x{}", val),
            }
        )
    }
}
impl Display for Opr {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f,
            "{}",
            match self {
                Opr::Mul => "*",
                Opr::Div => "/",
            }
        )
    }
}
impl Display for Don {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = self.0.to_string();
        self.1.iter().for_each(|(opr, num)| {
            s.push_str(&opr.to_string());
            s.push_str(&num.to_string());
        });
        write!(f, "{}", s)
    }
}
impl Display for Do2 {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{{{},{}}}", self.0, self.1)
    }
}
impl Display for Do3 {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{{{},{},{}}}", self.0, self.1, self.2)
    }
}

impl From<f32> for Num {
    fn from(value: f32) -> Self {
        Num::Num(value)
    }
}
impl From<i32> for Num {
    fn from(value: i32) -> Self {
        Num::Num(value as f32)
    }
}
impl From<&i32> for Num {
    fn from(value: &i32) -> Self {
        Num::Num(*value as f32)
    }
}
impl From<&str> for Num {
    fn from(value: &str) -> Self {
        Num::Hex(value.to_string())
    }
}
impl From<String> for Num {
    fn from(value: String) -> Self {
        Num::Hex(value)
    }
}

impl From<i32> for Don {
    fn from(value: i32) -> Self {
        don(value as f32)
    }
}
impl From<f32> for Don {
    fn from(value: f32) -> Self {
        don(Num::Num(value))
    }
}
impl From<&str> for Don {
    fn from(value: &str) -> Self {
        don(value)
    }
}
impl From<String> for Don {
    fn from(value: String) -> Self {
        don(value)
    }
}

impl From<Do3> for Do2 {
    fn from(value: Do3) -> Self {
        Do2(value.0, value.1)
    }
}
impl From<Do2> for (f32, f32) {
    fn from(value: Do2) -> Self {
        (value.0.f(), value.1.f())
    }
}
// impl From<(f32, f32)> for Do2 {
//     fn from(value: (f32, f32)) -> Self {
//         do2(value.0, value.1)
//     }
// }
pub fn dist(a: impl Into<Do2>, b: impl Into<Do2>) -> f32 {
    let (x1, y1) = a.into().into();
    let (x2, y2) = b.into().into();
    ((x1 - x2).powi(2) + (y1 - y2).powi(2)).sqrt()
}
pub fn deg(x: impl Into<Num>) -> Don {
    let x = x.into();
    don(x) * pi / 180
}

// impl From<Do2> for (i32, i32) {
//     fn from(value: Do2) -> Self {
//         (value.0.f() as i32, value.1.f() as i32)
//     }
// }
// impl From<(i32, i32)> for Do2 {
//     fn from(value: (i32, i32)) -> Self {
//         do2(value.0 as f32, value.1 as f32)
//     }
// }

impl<X: Into<Don>, Y: Into<Don>> From<(X, Y)> for Do2 {
    fn from((x, y): (X, Y)) -> Self {
        Do2(x.into(), y.into())
    }
}
impl<X: Into<Don>, Y: Into<Don>, Z: Into<Don>> From<(X, Y, Z)> for Do3 {
    fn from((x, y, z): (X, Y, Z)) -> Self {
        Do3(x.into(), y.into(), z.into())
    }
}
