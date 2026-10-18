use crate::prelude::*;

#[derive(Default, Clone, Deref, DerefMut)]
pub struct Fleets(pub Vec<(i32, Vec<Do2>)>);
use std::fmt::*;
impl Display for Fleets {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        self.iter().for_each(|(faction, distributions)| {
            s.push('{');
            s.push(' ');
            s.push_str(&faction.to_string());
            s.push(' ');
            s.push('{');
            distributions.iter().for_each(|distribution| {
                s.push('\n');
                s.push_str(&distribution.to_string());
            });
            if !distributions.is_empty() {
                s.push('\n');
            }
            s.push('}');
            s.push(' ');
            s.push('}');
        });
        write!(f, "{}", nlbrace(s, 1))
    }
}
impl Fleets {
    pub fn new<const N: usize>(fleets: [(i32, Vec<Do2>); N]) -> Self {
        Self(fleets.to_vec())
    }
}
pub fn fleet<const N: usize, T: Into<Do2> + Clone>(
    id: i32,
    distribution: [T; N],
) -> (i32, Vec<Do2>) {
    (
        id,
        distribution
            .as_ref()
            .to_vec()
            .into_iter()
            .map(|x| x.into())
            .collect(),
    )
}
