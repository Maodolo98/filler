
mod input;
mod solver;


use input::{parse_anfield, parse_piece, Anfield, Piece, Player, Round}; // Utilisé pour l'analyse des données d'entrée et les structures de données du jeu
use solver::{find_best_position, find_valid_position}; // Utilisé pour trouver des positions valides et optimales pour placer les pièces
use std::io::{self, BufRead, Write};

fn main() {
  
    
    // Accès à l'entrée standard pour lire les données du jeu
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Boucle principale du jeu qui continue jusqu'à ce que l'entrée soit vide (fin du jeu)
    loop {
        let mut anfield_grid: Vec<Vec<char>> = Vec::new();  // Grille du terrain "Anfield"
        let mut piece_shape: Vec<Vec<char>> = Vec::new();   // Forme de la pièce courante
        let mut player: String = String::new();             // Identifiant du joueur courant (p1 ou p2)
        let mut anfield_dimensions = Vec::new();            // Dimensions du terrain "Anfield"
        let mut piece_dimensions = Vec::new();              // Dimensions de la pièce courante

        // Lecture des lignes d'entrée pour remplir les données du tour de jeu
        while let Some(result) = lines.next() {
            let line = result.expect("Failed to read line");

            // Identification du joueur en fonction de la ligne d'entrée qui commence par "$$$"
            if line.starts_with("$$$") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                player = parts[2].to_string();
            }
            // Détection et analyse de la ligne de dimensions du terrain "Anfield"
            else if line.starts_with("Anfield") {
                parse_anfield(
                    &line,
                    &mut anfield_dimensions,
                    &mut lines,
                    &mut anfield_grid,
                );
            }
            // Détection et analyse de la ligne de dimensions de la pièce à placer
            else if line.starts_with("Piece") {
                parse_piece(line, &mut piece_dimensions, &mut lines, &mut piece_shape);

                // Définition des symboles qui représentent le joueur et l'adversaire
                let (e1, e2) = if player == "p1" { ('s', '$') } else { ('a', '@') };
                let (p1, p2) = if player == "p1" { ('@', 'a') } else { ('s', '$') };

                // Création d'une instance de Round contenant toutes les informations de jeu du tour actuel
                let round = Round {
                    anfield: Anfield {
                        width: anfield_dimensions[0],
                        height: anfield_dimensions[1],
                        grid: anfield_grid.clone(),
                    },
                    current_piece: Piece {
                        width: piece_dimensions[0],
                        height: piece_dimensions[1],
                        shape: piece_shape.clone(),
                    },
                    robot: Player { symbol1: p1, symbol2: p2 },
                    opponent: Player { symbol1: e1, symbol2: e2 },
                };

                // Recherche de toutes les positions valides où la pièce peut être placée
                let valid_positions = find_valid_position(&round);

                if !valid_positions.is_empty() {
                    // Si des positions valides sont trouvées, sélectionne la meilleure position
                    let chosen_position = find_best_position(&round, &valid_positions);
                    println!("{} {}", chosen_position.y, chosen_position.x); // Sortie des coordonnées
                    io::stdout().flush().unwrap(); // Vide la sortie pour s'assurer que le message est envoyé immédiatement
                } else {
                    // Si aucune position valide n'est trouvée, renvoie une position par défaut (0, 0)
                    println!("0 0");
                    io::stdout().flush().unwrap();
                }

                // Efface les données de la grille et de la pièce pour préparer le prochain tour
                piece_shape.clear();
                anfield_grid.clear();
            }
        }
    }
}
