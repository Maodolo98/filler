use std::cmp::Reverse;
use crate::input::Round;

const TIME_LIMIT: u128 = 3000; // Limite de temps en millisecondes pour éviter des calculs trop longs

// Structure de données pour représenter une Position sur le terrain
#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

// Fonction pour trouver toutes les positions valides où placer la pièce sur le terrain "Anfield"
pub fn find_valid_position(round: &Round) -> Vec<Position> {
    let mut valid_positions = Vec::new();
    let start_time = std::time::Instant::now();

    // Division du terrain en régions de taille fixe pour l'exploration
    let region_size = 20;
    let num_regions_x = (round.anfield.height + region_size - 1) / region_size;
    let num_regions_y = (round.anfield.width + region_size - 1) / region_size;

    // Calcul des scores heuristiques pour chaque région pour prioriser leur exploration
    let mut regions = vec![];
    for i in 0..num_regions_x {
        for j in 0..num_regions_y {
            let region_score = calculate_region_score(round, i, j, region_size);
            regions.push((Reverse(region_score), i, j));
        }
    }

    // Trie les régions par priorité (score) pour explorer celles qui sont les plus avantageuses d'abord
    regions.sort();

    // Parcourt les régions dans l'ordre de priorité
    for (_, x, y) in regions {
        let region_start_x = x * region_size;
        let region_start_y = y * region_size;
        let region_end_x = std::cmp::min((x + 1) * region_size, round.anfield.height);
        let region_end_y = std::cmp::min((y + 1) * region_size, round.anfield.width);

        // Parcourt chaque position dans la région sélectionnée pour trouver les placements valides
        for i in region_start_x..region_end_x {
            for j in region_start_y..region_end_y {
                if is_valid_placement(round, i, j) {
                    valid_positions.push(Position { x: i, y: j });
                }

                // Arrête si la limite de temps est dépassée
                if start_time.elapsed().as_millis() > TIME_LIMIT {
                    return valid_positions;
                }

                // Arrête la recherche après un nombre suffisant de positions valides
                if valid_positions.len() > 200 {
                    return valid_positions;
                }
            }
        }
    }
    valid_positions
}

// Vérifie si une position donnée est valide pour placer la pièce en cours
fn is_valid_placement(round: &Round, x: usize, y: usize) -> bool {
    let mut overlap_count = 0;

    // Parcourt la forme de la pièce et vérifie si elle peut être placée sur la grille
    for i in 0..round.current_piece.height {
        for j in 0..round.current_piece.width {
            if round.current_piece.shape[i][j] != '.' {
                let board_x = x + i;
                let board_y = y + j;

                // Si la pièce dépasse la bordure, le placement est invalide
                if board_x >= round.anfield.height || board_y >= round.anfield.width {
                    return false;
                }

                // Vérifie si la pièce entre en contact avec l'adversaire, ce qui rendrait la position invalide
                if round.anfield.grid[board_x][board_y] == round.opponent.symbol1
                    || round.anfield.grid[board_x][board_y] == round.opponent.symbol2
                {
                    return false;
                }

                // Vérifie si la pièce chevauche la position d'un symbole du robot (le joueur), ce qui est requis
                if round.anfield.grid[board_x][board_y] == round.robot.symbol1
                    || round.anfield.grid[board_x][board_y] == round.robot.symbol2
                {
                    overlap_count += 1;
                }
            }
        }
    }

    overlap_count == 1 // Valide si la pièce chevauche exactement une fois le symbole du joueur
}

// Calcule le score d'une région du terrain en fonction des symboles présents
fn calculate_region_score(round: &Round, x: usize, y: usize, region_size: usize) -> i32 {
    let region_start_x = x * region_size;
    let region_start_y = y * region_size;
    let region_end_x = std::cmp::min((x + 1) * region_size, round.anfield.height);
    let region_end_y = std::cmp::min((y + 1) * region_size, round.anfield.width);

    let mut player_count = 0;
    let mut opponent_count = 0;

    // Compte les symboles du joueur et de l'adversaire dans la région pour estimer l'opportunité
    for i in region_start_x..region_end_x {
        for j in region_start_y..region_end_y {
            if round.anfield.grid[i][j] == round.robot.symbol1
                || round.anfield.grid[i][j] == round.robot.symbol2
            {
                player_count += 1;
            } else if round.anfield.grid[i][j] == round.opponent.symbol1
                || round.anfield.grid[i][j] == round.opponent.symbol2
            {
                opponent_count += 1;
            }
        }
    }

    // Retourne un score qui favorise les régions avec une présence forte du joueur par rapport à l'adversaire
    player_count * 10 - opponent_count
}

// Sélectionne la meilleure position parmi les positions valides en minimisant la distance à l'adversaire
pub fn find_best_position(round: &Round, valid_positions: &[Position]) -> Position {
    *valid_positions
        .iter()
        .min_by_key(|&&pos| calculate_min_distance(round, pos))
        .unwrap_or(&Position { x: 0, y: 0 })
}

// Calcule la distance minimale entre une position et les positions occupées par l'adversaire
fn calculate_min_distance(round: &Round, pos: Position) -> i32 {
    let mut min_distance = std::i32::MAX;

    // Parcourt le terrain pour trouver la distance à l'adversaire
    for i in 0..round.anfield.height {
        for j in 0..round.anfield.width {
            if round.anfield.grid[i][j] == round.opponent.symbol1
                || round.anfield.grid[i][j] == round.opponent.symbol2
            {
                let distance = (i as i32 - pos.x as i32).abs() + (j as i32 - pos.y as i32).abs();
                min_distance = std::cmp::min(min_distance, distance);
            }
        }
    }

    min_distance
}
