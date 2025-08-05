use rand::{ rng, seq::SliceRandom };

#[derive(Debug)]
struct Deck {
    cards: Vec<String>,
}

// inherent implemention
// In inherent implementation the struct and implementation defination are same.
// self for the struct. In inherent implementation we have return type self which is same as deck.
impl Deck {
    fn new() -> Self {
        let suits = ["Hearts", "Spades", "Diamonds"];
        let values = ["Ace", "Two", "Three"];

        let mut cards = vec![];

        for suit in suits {
            for value in values {
                let card = format!("{} of {}", value, suit);
                cards.push(card);
            }
        }
        // implicit return
        Deck { cards }
    }

    fn shuffle(&mut self) {
        let mut rng = rng();
        self.cards.shuffle(&mut rng);
    }

    fn deal(&mut self, num: usize) -> Vec<String> {
        self.cards.split_off(self.cards.len() - num)
    }
}

fn main() {
    let mut deck = Deck::new();
    deck.shuffle();

    let cards = deck.deal(3);

    println!("Here is your deck {:#?}", deck.cards);
    println!("Here is your deck {:#?}", cards);
}
