use crate::{Algorithm, Bins};
use pyo3::{exceptions::PyValueError, prelude::*};

fn parse(name: &str) -> PyResult<Algorithm> {
    match name {
        "ff" => Ok(Algorithm::FirstFit),
        "ffd" => Ok(Algorithm::FirstFitDecreasing),
        "bfd" => Ok(Algorithm::BestFitDecreasing),
        _ => Err(PyValueError::new_err("expected ff, ffd or bfd")),
    }
}

/// Return lists of original indices. Only balanced accepts a DP multiple.
#[pyfunction(signature = (lengths, capacity, *, algorithm="balanced", multiple=1))]
fn pack(
    py: Python<'_>,
    lengths: Vec<usize>,
    capacity: usize,
    algorithm: &str,
    multiple: usize,
) -> PyResult<Bins> {
    if algorithm == "balanced" {
        return py
            .detach(|| crate::pack(&lengths, capacity, multiple))
            .ok_or_else(|| PyValueError::new_err("multiple must be positive"));
    }
    if multiple != 1 {
        return Err(PyValueError::new_err(
            "multiple requires algorithm='balanced'",
        ));
    }
    let rule = parse(algorithm)?;
    Ok(py.detach(|| crate::pack_with(&lengths, capacity, rule)))
}

/// Count bins without rebalancing or allocating index lists.
#[pyfunction(signature = (lengths, capacity, *, algorithm="bfd"))]
fn bin_count(
    py: Python<'_>,
    lengths: Vec<usize>,
    capacity: usize,
    algorithm: &str,
) -> PyResult<usize> {
    let rule = parse(algorithm)?;
    Ok(py.detach(|| crate::bin_count(&lengths, capacity, rule)))
}

#[pymodule]
fn seqpack(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(pack, m)?)?;
    m.add_function(wrap_pyfunction!(bin_count, m)?)?;
    Ok(())
}
