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
pub fn partition(space: usize, amount_of_boxes: usize) -> Vec<BoxPlacement> {
    let mut box_places = Vec::new();

    // start = w(n) / b
    // end = w(n + 1) / b
    for n in 0..amount_of_boxes {
        // These are variables so in the future when gap and padding are in
        let start = (space * n) / amount_of_boxes;
        let end = (space * (n + 1)) / amount_of_boxes;

        box_places.push(BoxPlacement { start, end });
    }

    box_places
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_box_gets_partitioned() {
        assert_eq!(partition(640, 3).last().unwrap().end, 640);
    }
}
