use verdigris_server::CardView;

pub fn annotate_card(
    card: &mut CardView,
    id: u64,
    question_open: bool,
    playable: &[u64],
    candidates: &[u64],
    selected: &[u64],
    lifted: &[u64],
) {
    card.flags &= !(CardView::IS_PLAYABLE
        | CardView::IS_SELECTED
        | CardView::IS_DIMMED
        | CardView::IS_LIFTED);
    if lifted.contains(&id) {
        card.flags |= CardView::IS_LIFTED;
    }
    if question_open {
        if candidates.contains(&id) || selected.contains(&id) {
            card.flags |= CardView::IS_SELECTED;
        } else {
            card.flags |= CardView::IS_DIMMED;
        }
    } else {
        if playable.contains(&id) {
            card.flags |= CardView::IS_PLAYABLE;
        }
        if selected.contains(&id) {
            card.flags |= CardView::IS_SELECTED;
        }
    }
}

// no test_usage necessary
