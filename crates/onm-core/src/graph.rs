use std::collections::{BTreeMap, BTreeSet};

pub type Id = u32;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Number,
    Bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Wave,
    Number,
    Add,
    Multiply,
    Greater,
    Scope,
    Lamp,
}
impl Kind {
    pub fn ports(self) -> (&'static [Type], Option<Type>) {
        use Type::{Bool, Number};
        match self {
            Self::Wave | Self::Number => (&[], Some(Number)),
            Self::Add | Self::Multiply => (&[Number, Number], Some(Number)),
            Self::Greater => (&[Number, Number], Some(Bool)),
            Self::Scope => (&[Number], None),
            Self::Lamp => (&[Bool], None),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Data(u8),
    Order,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: Id,
    pub to: Id,
    pub link: Link,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Duplicate,
    Unknown,
    Port,
    TypeMismatch,
    Occupied,
    Cycle,
}
#[derive(Default, Debug)]
pub struct Graph {
    nodes: BTreeMap<Id, Kind>,
    edges: BTreeMap<Id, Edge>,
}
impl Graph {
    pub fn add(&mut self, id: Id, kind: Kind) -> Result<(), Error> {
        if self.nodes.contains_key(&id) {
            return Err(Error::Duplicate);
        }
        self.nodes.insert(id, kind);
        Ok(())
    }
    pub fn remove(&mut self, id: Id) {
        self.nodes.remove(&id);
        self.edges.retain(|_, e| e.from != id && e.to != id);
    }
    pub fn connect(&mut self, id: Id, e: Edge) -> Result<(), Error> {
        if self.edges.contains_key(&id) || self.edges.values().any(|v| *v == e) {
            return Err(Error::Duplicate);
        }
        let source = self.nodes.get(&e.from).ok_or(Error::Unknown)?;
        let target = self.nodes.get(&e.to).ok_or(Error::Unknown)?;
        if let Link::Data(port) = e.link {
            let expected = target.ports().0.get(usize::from(port)).ok_or(Error::Port)?;
            if source.ports().1.ok_or(Error::Port)? != *expected {
                return Err(Error::TypeMismatch);
            }
            if self
                .edges
                .values()
                .any(|v| v.to == e.to && v.link == e.link)
            {
                return Err(Error::Occupied);
            }
        }
        self.edges.insert(id, e);
        if self.layers().is_err() {
            self.edges.remove(&id);
            return Err(Error::Cycle);
        }
        Ok(())
    }
    /// Each layer is independent with respect to explicit and data dependencies.
    pub fn layers(&self) -> Result<Vec<Vec<Id>>, Error> {
        let mut degree: BTreeMap<_, usize> = self.nodes.keys().map(|&id| (id, 0)).collect();
        let mut next = BTreeMap::<Id, Vec<Id>>::new();
        for e in self.edges.values() {
            *degree.get_mut(&e.to).ok_or(Error::Unknown)? += 1;
            next.entry(e.from).or_default().push(e.to);
        }
        let mut ready: BTreeSet<_> = degree
            .iter()
            .filter_map(|(&id, &n)| (n == 0).then_some(id))
            .collect();
        let mut layers = vec![];
        let mut remaining = degree.len();
        while !ready.is_empty() {
            let row: Vec<_> = std::mem::take(&mut ready).into_iter().collect();
            remaining -= row.len();
            for id in &row {
                for to in next.get(id).into_iter().flatten() {
                    let n = degree.get_mut(to).ok_or(Error::Unknown)?;
                    *n -= 1;
                    if *n == 0 {
                        ready.insert(*to);
                    }
                }
            }
            layers.push(row);
        }
        if remaining == 0 {
            Ok(layers)
        } else {
            Err(Error::Cycle)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn data(from: Id, to: Id, p: u8) -> Edge {
        Edge {
            from,
            to,
            link: Link::Data(p),
        }
    }
    fn sample() -> Graph {
        let mut g = Graph::default();
        for (id, k) in [
            Kind::Wave,
            Kind::Number,
            Kind::Multiply,
            Kind::Scope,
            Kind::Lamp,
        ]
        .into_iter()
        .enumerate()
        {
            g.add(id as Id, k).unwrap();
        }
        g
    }
    #[test]
    fn rejects_invalid_wires() {
        let mut g = sample();
        assert_eq!(g.add(0, Kind::Lamp), Err(Error::Duplicate));
        assert_eq!(g.connect(1, data(0, 4, 0)), Err(Error::TypeMismatch));
        assert_eq!(g.connect(1, data(0, 2, 2)), Err(Error::Port));
        assert_eq!(g.connect(1, data(3, 2, 1)), Err(Error::Port));
        assert_eq!(g.connect(1, data(8, 2, 0)), Err(Error::Unknown));
        g.connect(1, data(0, 2, 0)).unwrap();
        assert_eq!(g.connect(2, data(1, 2, 0)), Err(Error::Occupied));
    }
    #[test]
    fn parallel_and_sequence() {
        let mut g = sample();
        g.connect(1, data(0, 2, 0)).unwrap();
        g.connect(2, data(1, 2, 1)).unwrap();
        g.connect(3, data(2, 3, 0)).unwrap();
        let order = |from, to| Edge {
            from,
            to,
            link: Link::Order,
        };
        assert_eq!(g.connect(4, order(3, 0)), Err(Error::Cycle));
        assert_eq!(g.layers().unwrap(), vec![vec![0, 1, 4], vec![2], vec![3]]);
        g.connect(4, order(3, 4)).unwrap();
        assert_eq!(
            g.layers().unwrap(),
            vec![vec![0, 1], vec![2], vec![3], vec![4]]
        );
        g.remove(2);
        assert_eq!(g.layers().unwrap(), vec![vec![0, 1, 3], vec![4]]);
    }
}
