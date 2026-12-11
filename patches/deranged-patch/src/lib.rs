use rand::seq::SliceRandom;
use rand::thread_rng;

/// Create a derangement of the given slice
pub fn derange<T>(slice: &mut [T]) {
    let mut rng = thread_rng();
    let mut indices: Vec<usize> = (0..slice.len()).collect();
    
    loop {
        indices.shuffle(&mut rng);
        if indices.iter().enumerate().all(|(i, &j)| i != j) {
            break;
        }
    }
    
    let mut result = Vec::with_capacity(slice.len());
    for &i in &indices {
        result.push(std::mem::replace(&mut slice[i], std::mem::take(&mut slice[i])));
    }
    slice.copy_from_slice(&result);
}
