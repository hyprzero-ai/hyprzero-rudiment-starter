//! Edit this function to process interleaved left and right samples.
pub(super) fn process(input: &[f32], output: &mut [f32]) {
    output.copy_from_slice(input);
}

#[cfg(test)]
mod tests {
    #[test]
    fn passes_both_channels_through() {
        let input = [0.75, -0.5, -0.25, 0.125];
        let mut output = [0.0; 4];
        super::process(&input, &mut output);
        assert_eq!(output, input);
    }
}
