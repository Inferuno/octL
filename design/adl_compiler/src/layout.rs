//! turns a tree into a partitioned/sectioned layout

/// The placement of a box
#[derive(Debug, PartialEq)]
pub struct BoxPlacement {
    /// The start of the box's x
    pub start: usize,
    /// The end of the box's x
    pub end: usize,
}

/// Partitions the space into equal sized boxes
pub fn partition(space: usize, shares: &[f32]) -> Vec<BoxPlacement> {
    let space = space as f32;

    let mut box_places = Vec::new();

    let mut taken: f32 = 0.0;

    let all_shares: f32 = shares.iter().sum();

    // start = space × shares taken before me / all shares
    // end = space × (shares taken before me + my share) / all shares
    for n in shares {
        // These are variables so in the future when gap and padding are in
        let start = ((space * taken) / all_shares).round() as usize;
        let end = ((space * (taken + n)) / all_shares).round() as usize;

        box_places.push(BoxPlacement { start, end });

        taken += n
    }

    box_places
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_box_gets_partitioned() {
        assert_eq!(
            partition(640, &vec![1.0, 1.0, 1.0]).last().unwrap().end,
            640
        );
    }

    #[test]
    fn shares_are_split() {
        assert_eq!(partition(640, &vec![3.0, 1.0]).last().unwrap().end, 640);
    }
}
