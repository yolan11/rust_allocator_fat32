#![no_std]

#[cfg(test)]
extern crate std;

///Fonction pour valider la construction en no_std
pub fn answer() -> u32 {
    42
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answer_is_correct() {
    	assert_eq!(answer(), 42);
    }
}
