// ---------------- [ File: icentral-graph/src/read_graph.rs ]
crate::ix!();

impl<GH: BccGraphHashInterface> ReadGraph for Graph<GH> {
    type Error = BetweennessCentralityError;

    /// Reads a vertex count, an edge count and one pair of zero-based vertex IDs
    /// per edge, with ASCII whitespace between the numbers.
    fn read_graph(&mut self, path: &str) -> Result<(), Self::Error> {
        let input = BufReader::new(File::open(path)?);
        let parsed = read_graph_from(&self.name(), input)?;
        *self = parsed;
        Ok(())
    }
}

fn read_graph_from<GH: BccGraphHashInterface>(
    name: &str,
    mut input: impl BufRead,
) -> Result<Graph<GH>, BetweennessCentralityError> {
    let n = read_number(&mut input)?.ok_or_else(|| invalid_graph("missing vertex count"))?;
    let m = read_number(&mut input)?.ok_or_else(|| invalid_graph("missing edge count"))?;
    if n > isize::MAX as usize / std::mem::size_of::<Vec<NodeId>>() {
        return Err(invalid_graph(
            "vertex count exceeds the addressable graph size",
        ));
    }

    let mut graph = Graph::empty(name);
    graph.init_size(n);
    for i in 0..m {
        let u = read_number(&mut input)?
            .ok_or_else(|| invalid_graph(format!("missing first endpoint of edge {i}")))?;
        let v = read_number(&mut input)?
            .ok_or_else(|| invalid_graph(format!("missing second endpoint of edge {i}")))?;
        if u >= n || v >= n {
            return Err(invalid_graph(format!(
                "edge {i} has an endpoint outside 0..{n}"
            )));
        }
        graph.insert_edge(&Edge::new_with_ids(u, v))?;
    }
    if read_number(&mut input)?.is_some() {
        return Err(invalid_graph("unexpected data after the declared edges"));
    }
    Ok(graph)
}

fn invalid_graph(msg: impl Into<String>) -> BetweennessCentralityError {
    BetweennessCentralityError::DataMismatch { msg: msg.into() }
}

fn read_number(input: &mut impl BufRead) -> Result<Option<usize>, BetweennessCentralityError> {
    let mut number: Option<usize> = None;
    loop {
        let bytes = input.fill_buf()?;
        if bytes.is_empty() {
            return Ok(number);
        }
        for (index, &byte) in bytes.iter().enumerate() {
            if byte.is_ascii_whitespace() {
                if number.is_some() {
                    input.consume(index + 1);
                    return Ok(number);
                }
            } else if byte.is_ascii_digit() {
                number = Some(
                    number
                        .unwrap_or(0)
                        .checked_mul(10)
                        .and_then(|value| value.checked_add(usize::from(byte - b'0')))
                        .ok_or_else(|| invalid_graph("integer in graph input is out of range"))?,
                );
            } else {
                return Err(invalid_graph(format!(
                    "invalid graph input byte 0x{byte:02x}"
                )));
            }
        }
        let consumed = bytes.len();
        input.consume(consumed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffered_numbers_support_whitespace_empty_input_and_split_tokens() {
        let mut input = BufReader::with_capacity(1, &b"  \t25\r\n10 0 9"[..]);
        for expected in [25, 10, 0, 9] {
            assert_eq!(read_number(&mut input).unwrap(), Some(expected));
        }
        assert_eq!(read_number(&mut input).unwrap(), None);
    }

    #[test]
    fn buffered_numbers_reject_invalid_and_overflowing_values() {
        assert!(read_number(&mut &b"2x"[..]).is_err());
        let overflow = format!("{}0", usize::MAX);
        assert!(read_number(&mut overflow.as_bytes()).is_err());
    }
}
