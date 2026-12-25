pub fn ease_drawer() -> impl Fn(f32) -> f32 {
    cubic_bezier(0.215, 0.61, 0.355, 1.)
}

fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Fn(f32) -> f32 {
    let at = |a: f32, b: f32, t: f32| 3. * a * t * (1. - t).powi(2) + 3. * b * t * t * (1. - t) + t * t * t;
    move |x| {
        let (mut low, mut high) = (0., 1.);
        for _ in 0..16 {
            let middle = (low + high) / 2.;
            if at(x1, x2, middle) < x { low = middle } else { high = middle }
        }
        at(y1, y2, (low + high) / 2.)
    }
}

#[cfg(test)]
mod tests {
    use super::ease_drawer;

    #[test]
    fn the_curve_starts_and_ends_in_place() {
        let curve = ease_drawer();
        assert!(curve(0.) < 0.01 && curve(1.) > 0.99 && curve(0.5) > 0.5);
    }
}
