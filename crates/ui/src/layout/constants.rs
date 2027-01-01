/// Width of the board design space in pixels: the mock-up board at 1280 x 800.
pub const DESIGN_WIDTH: f32 = 1280.0;

/// Height of the board design space in pixels.
pub const DESIGN_HEIGHT: f32 = 800.0;

/// Width of the portrait board design space in pixels: the mock-up board at 800 x 1280.
pub const PORTRAIT_DESIGN_WIDTH: f32 = 800.0;

/// Height of the portrait board design space in pixels.
pub const PORTRAIT_DESIGN_HEIGHT: f32 = 1280.0;

/// Portrait creature card width in design pixels (factor 1.12 on the 140-unit card).
pub const PORTRAIT_CREATURE_CARD_WIDTH: f32 = 156.8;

/// Portrait creature card height in design pixels.
pub const PORTRAIT_CREATURE_CARD_HEIGHT: f32 = PORTRAIT_CREATURE_CARD_WIDTH * 110.0 / 140.0;

/// Portrait back-row card width in design pixels (factor 0.92 on the 140-unit card).
pub const PORTRAIT_BACK_CARD_WIDTH: f32 = 128.8;

/// Portrait back-row card height in design pixels.
pub const PORTRAIT_BACK_CARD_HEIGHT: f32 = PORTRAIT_BACK_CARD_WIDTH * 110.0 / 140.0;

/// Design top of the opponent's portrait back row.
pub const PORTRAIT_OPPONENT_BACK_ROW_Y: f32 = 46.0;

/// Design top of the opponent's portrait creature row.
pub const PORTRAIT_OPPONENT_CREATURE_ROW_Y: f32 = 186.0;

/// Design top of the own portrait creature row.
pub const PORTRAIT_OWN_CREATURE_ROW_Y: f32 = 578.0;

/// Design top of the own portrait back row.
pub const PORTRAIT_OWN_BACK_ROW_Y: f32 = 752.0;

/// Design centre x of the portrait creature rows and the own hand.
pub const PORTRAIT_BOARD_CENTRE_X: f32 = 400.0;

/// Design left edge of the portrait creature rows; their right edge is the same distance from 800.
pub const PORTRAIT_CREATURE_ROW_X: f32 = 24.0;

/// Design left edge of the portrait back rows' left group.
pub const PORTRAIT_BACK_LEFT_X: f32 = 34.0;

/// Design right edge of the portrait back rows' left group.
pub const PORTRAIT_BACK_LEFT_END_X: f32 = 348.0;

/// Design left edge of the portrait back rows' right group.
pub const PORTRAIT_BACK_RIGHT_X: f32 = 452.0;

/// Design right edge of the opponent's portrait back-row right group, before the piles.
pub const PORTRAIT_OPPONENT_BACK_RIGHT_END_X: f32 = 616.0;

/// Design right edge of the own portrait back-row right group.
pub const PORTRAIT_OWN_BACK_RIGHT_END_X: f32 = 766.0;

/// Design left edge of the portrait avatars (they stand on the board centre).
pub const PORTRAIT_AVATAR_X: f32 = 358.0;

/// Design top of the opponent's portrait avatar.
pub const PORTRAIT_OPPONENT_AVATAR_Y: f32 = 40.0;

/// Design top of the own portrait avatar, between the two groups of the own back row.
pub const PORTRAIT_OWN_AVATAR_Y: f32 = 746.0;

/// Largest board scale; bigger windows keep the design size and leave room around it.
pub const MAX_BOARD_SCALE: f32 = 2.0;

/// Battlefield card width in design pixels.
pub const FIELD_CARD_WIDTH: f32 = 161.0;

/// Battlefield card height in design pixels: the 140:110 shape at the mock-up's 1.15 draw.
pub const FIELD_CARD_HEIGHT: f32 = FIELD_CARD_WIDTH * 110.0 / 140.0;

/// Preferred battlefield tile height in pixels: the battlefield shape is
/// 140:110, so the height follows the preferred width in this one place.
pub const PREFERRED_FIELD_TILE_HEIGHT: f32 = FIELD_CARD_HEIGHT;

/// Smallest row scale relative to the design size; below it cards overlap instead of shrinking.
pub const MIN_ROW_SCALE: f32 = 0.5;

/// Horizontal gap between adjacent battlefield cards in design pixels.
pub const FIELD_TILE_GAP: f32 = 14.0;

/// Design top of the opponent's back row (lands and mana artifacts).
pub const OPPONENT_BACK_ROW_Y: f32 = 24.0;

/// Design top of the opponent creature row.
pub const OPPONENT_CREATURE_ROW_Y: f32 = 164.0;

/// Design top of the own creature row.
pub const OWN_CREATURE_ROW_Y: f32 = 312.0;

/// Design top of the own back row (lands and mana artifacts).
pub const OWN_BACK_ROW_Y: f32 = 452.0;

/// Design centre x of the creature rows and the own hand.
pub const BOARD_CENTRE_X: f32 = 640.0;

/// Design left edge of the own back row's left group (land piles, tapped lands, mana artifacts).
pub const OWN_BACK_LEFT_X: f32 = 44.0;

/// Design left edge of the opponent back row's left group.
pub const OPPONENT_BACK_LEFT_X: f32 = 72.0;

/// Design right edge of the back rows' left group.
pub const BACK_LEFT_END_X: f32 = 580.0;

/// Design left edge of the back rows' right group (every other non-creature, non-land permanent).
pub const BACK_RIGHT_X: f32 = 702.0;

/// Design right edge of the back rows' right group.
pub const BACK_RIGHT_END_X: f32 = 1046.0;

/// Avatar size in design pixels.
pub const AVATAR_SIZE_DESIGN: f32 = 84.0;

/// Design left edge of the avatars (they stand on the board centre).
pub const AVATAR_X: f32 = 598.0;

/// Design top of the opponent avatar.
pub const OPPONENT_AVATAR_Y: f32 = 30.0;

/// Design top of the own avatar, between the two groups of the own back row.
pub const OWN_AVATAR_Y: f32 = 560.0;

/// Life plate width in design pixels.
pub const LIFE_PLATE_WIDTH_DESIGN: f32 = 62.0;

/// Life plate height in design pixels.
pub const LIFE_PLATE_HEIGHT_DESIGN: f32 = 32.0;

/// Distance from an avatar's top to its life plate's top, in design pixels.
pub const LIFE_PLATE_TOP_DESIGN: f32 = 66.0;

/// Own hand card width in design pixels.
pub const HAND_CARD_WIDTH_DESIGN: f32 = 150.0;

/// Own hand card height in design pixels.
pub const HAND_CARD_HEIGHT_DESIGN: f32 = 209.0;

/// Resting step between neighbouring own hand cards in design pixels.
pub const HAND_STEP_DESIGN: f32 = 92.0;

/// Design top of the centre own hand card.
pub const HAND_TOP_DESIGN: f32 = 682.0;

/// Turn of a hand card per step from the middle, in degrees.
pub const HAND_TILT_PER_STEP_DEG: f32 = 2.5;

/// Drop of a hand card per squared step from the middle, in design pixels.
pub const HAND_DROP_PER_STEP_SQUARED: f32 = 3.5;

/// Number of hand cards the fan is laid out for; more cards shrink the step, not the fan.
pub const HAND_FAN_CARDS: f32 = 7.0;

/// Width of the hand fan in design pixels at seven cards: the card plus six steps.
pub const HAND_FAN_WIDTH_DESIGN: f32 =
    HAND_STEP_DESIGN.mul_add(HAND_FAN_CARDS - 1.0, HAND_CARD_WIDTH_DESIGN);

/// How far a hovered hand card rises, in design pixels: until it stands wholly inside the
/// window (its resting bottom overflows by the design hand top plus height minus 800, and
/// growing it by a quarter adds as much again).
pub const HAND_HOVER_LIFT_DESIGN: f32 = 143.25;

/// Size of a hovered landscape hand card relative to its resting size.
pub const HAND_HOVER_SCALE: f32 = 1.25;

/// Portrait hand card width in design pixels.
pub const PORTRAIT_HAND_CARD_WIDTH_DESIGN: f32 = 184.0;

/// Portrait hand card height in design pixels.
pub const PORTRAIT_HAND_CARD_HEIGHT_DESIGN: f32 = 257.0;

/// Design top of the centre portrait hand card.
pub const PORTRAIT_HAND_TOP_DESIGN: f32 = 1022.0;

/// Width of the portrait hand fan in design pixels at seven cards.
pub const PORTRAIT_HAND_FAN_WIDTH_DESIGN: f32 =
    HAND_STEP_DESIGN.mul_add(HAND_FAN_CARDS - 1.0, PORTRAIT_HAND_CARD_WIDTH_DESIGN);

/// Size of a hovered portrait hand card relative to its resting size.
pub const PORTRAIT_HAND_HOVER_SCALE: f32 = 1.15;

/// How far a hovered portrait hand card rises, in design pixels: until the grown card
/// (1022 + 257 x 1.15) stands wholly inside the 1280-high design window.
pub const PORTRAIT_HAND_HOVER_LIFT_DESIGN: f32 = 37.55;

/// Design centre x of the portrait opponent hand backs.
pub const PORTRAIT_OPPONENT_HAND_CENTRE_X: f32 = 400.0;

/// Design top of the portrait opponent hand backs; they stand partly above the window.
pub const PORTRAIT_OPPONENT_HAND_TOP: f32 = -64.0;

/// Opponent hand card-back width in design pixels.
pub const OPPONENT_HAND_CARD_WIDTH: f32 = 62.0;

/// Opponent hand card-back height in design pixels.
pub const OPPONENT_HAND_CARD_HEIGHT: f32 = 87.0;

/// Resting step between neighbouring opponent hand card backs in design pixels.
pub const OPPONENT_HAND_STEP: f32 = 36.0;

/// Design centre x of the opponent's hand backs.
pub const OPPONENT_HAND_CENTRE_X: f32 = 635.0;

/// Design top of the opponent's hand backs; they stand partly above the window.
pub const OPPONENT_HAND_TOP: f32 = -62.0;

/// Library and graveyard card width in design pixels.
pub const PILE_CARD_WIDTH: f32 = 64.0;

/// Library and graveyard card height in design pixels.
pub const PILE_CARD_HEIGHT: f32 = 90.0;

/// Distance between the library and graveyard pile origins in design pixels.
pub const PILE_SPACING: f32 = 80.0;

/// Design left edge of the own library pile.
pub const OWN_LIBRARY_X: f32 = 32.0;

/// Design top of the own piles.
pub const OWN_PILES_Y: f32 = 676.0;

/// Design left edge of the opponent's portrait library pile.
pub const PORTRAIT_OPPONENT_LIBRARY_X: f32 = 628.0;

/// Design top of the opponent's portrait piles.
pub const PORTRAIT_OPPONENT_PILES_Y: f32 = 40.0;

/// Design top of the own portrait piles.
pub const PORTRAIT_OWN_PILES_Y: f32 = 898.0;

/// Design left edge of the own portrait library pile (the same distance as in landscape).
pub const PORTRAIT_OWN_LIBRARY_X: f32 = 32.0;

/// Design left edge of the opponent library pile.
pub const OPPONENT_LIBRARY_X: f32 = 1098.0;

/// Design top of the opponent piles.
pub const OPPONENT_PILES_Y: f32 = 30.0;

/// Offset of one pile layer from the next in design pixels.
pub const PILE_LAYER_OFFSET: f32 = 2.5;

/// Layers behind the top card of a big pile.
pub const PILE_LAYERS_LARGE: usize = 4;

/// Design left edge of the portrait turn marks and turn text.
pub const PORTRAIT_TURN_X: f32 = 206.0;

/// Design width of the portrait turn marks and turn text.
pub const PORTRAIT_TURN_WIDTH: f32 = 200.0;

/// Design top of the portrait turn text.
pub const PORTRAIT_TURN_TEXT_Y: f32 = 944.0;

/// Design left edge of the portrait attack button.
pub const PORTRAIT_QUIET_BUTTON_X: f32 = 414.0;

/// Design width of the portrait attack button: its two wrapped lines fit.
pub const PORTRAIT_QUIET_BUTTON_WIDTH: f32 = 170.0;

/// Design left edge of the portrait pass button: wide enough that
/// "something happens" fits at 12 real pixels with 6 pixels to spare.
pub const PORTRAIT_PASS_BUTTON_X: f32 = 350.0;

/// Design width of the portrait pass button.
pub const PORTRAIT_PASS_BUTTON_WIDTH: f32 = 274.0;

/// Design y of the first portrait quiet button.
pub const PORTRAIT_PASS_BUTTON_Y: f32 = 854.0;

/// Design y of the second portrait quiet button.
pub const PORTRAIT_ATTACK_BUTTON_Y: f32 = 938.0;

/// Design left edge of the portrait main button.
pub const PORTRAIT_MAIN_BUTTON_X: f32 = 632.0;

/// Design y of the portrait main button.
pub const PORTRAIT_MAIN_BUTTON_Y: f32 = 854.0;

/// Design width of the portrait main button.
pub const PORTRAIT_MAIN_BUTTON_WIDTH: f32 = 140.0;

/// Design height of the portrait main button.
pub const PORTRAIT_MAIN_BUTTON_HEIGHT: f32 = 84.0;

/// Design bottom of the portrait prompt and toast text, centred on x 310.
pub const PORTRAIT_PROMPT_BOTTOM_Y: f32 = 566.0;

/// Design left edge of the portrait prompt and toast text (310 - 480 / 2).
pub const PORTRAIT_PROMPT_X: f32 = 70.0;

/// Design width of the portrait prompt and toast text.
pub const PORTRAIT_PROMPT_WIDTH: f32 = 480.0;

/// Design left edge of the right column.
pub const RIGHT_COLUMN_X: f32 = 1062.0;

/// Design width of the right column.
pub const RIGHT_COLUMN_WIDTH: f32 = 194.0;

/// Design top of the turn text in the right column.
pub const TURN_TEXT_Y: f32 = 616.0;

/// Height of the turn text in the right column in design pixels: the text alone, no plate.
pub const TURN_TEXT_HEIGHT: f32 = 20.0;

/// Design y of the main button in the right column.
pub const MAIN_BUTTON_Y: f32 = 642.0;

/// Design height of the main button.
pub const MAIN_BUTTON_HEIGHT: f32 = 50.0;

/// Design y of the "Pass until something happens" button.
pub const PASS_BUTTON_Y: f32 = 700.0;

/// Design y of the "Attack with all" button.
pub const ATTACK_BUTTON_Y: f32 = 736.0;

/// Design height of the quiet right-column buttons.
pub const QUIET_BUTTON_HEIGHT: f32 = 30.0;

/// Design bottom of the prompt text in the right column; the text stands above it.
pub const PROMPT_BOTTOM_Y: f32 = 578.0;

/// Height of the prompt text in the right column in design pixels.
pub const PROMPT_TEXT_HEIGHT: f32 = 40.0;

/// Design bottom of the toast text in the right column, above the prompt.
pub const TOAST_BOTTOM_Y: f32 = 532.0;

/// Height of the toast text in the right column in design pixels.
pub const TOAST_TEXT_HEIGHT: f32 = 40.0;

/// Design y of the portrait midline, midway between the two creature rows.
pub const PORTRAIT_MIDLINE_Y: f32 = 444.0;

/// Distance from the portrait board centre (400) to the midline's left end at x 60.
pub const PORTRAIT_MIDLINE_CENTRE_LEFT_DISTANCE: f32 = 340.0;

/// Distance from the portrait board centre (400) to the midline's right end at x 560.
pub const PORTRAIT_MIDLINE_CENTRE_RIGHT_DISTANCE: f32 = 160.0;

/// Design y of the portrait info and "New game" buttons, below the opponent's creatures.
pub const PORTRAIT_MIDLINE_BUTTON_Y: f32 = 340.0;

/// Design height of the portrait info, "New game" and "Concede" buttons: at a
/// 390-wide phone (scale 0.4875) this is about 42 real pixels, at least 40.
pub const PORTRAIT_MIDLINE_BUTTON_HEIGHT: f32 = 86.0;

/// Design left edge of the portrait "New game" button, right of the square
/// portrait info button with one gap between them.
pub const PORTRAIT_NEW_GAME_BUTTON_X: f32 = 122.0;

/// Design width of the portrait "New game" and "Concede" buttons: room for
/// their text at a readable size on a phone.
pub const PORTRAIT_NEW_GAME_BUTTON_WIDTH: f32 = 176.0;

/// Design y of the midline, midway between the two creature rows.
pub const MIDLINE_Y: f32 = 301.0;

/// Distance from the board centre to the midline's left end in design pixels.
pub const MIDLINE_CENTRE_LEFT_DISTANCE: f32 = 390.0;

/// Distance from the board centre to the midline's right end in design pixels.
pub const MIDLINE_CENTRE_RIGHT_DISTANCE: f32 = 370.0;

/// Design left edge of the info button, at the height of the midline.
pub const INFO_BUTTON_X: f32 = 28.0;

/// Design left edge of the "New game" button, at the height of the midline.
pub const NEW_GAME_BUTTON_X: f32 = 62.0;

/// Width of the "New game" button in design pixels.
pub const NEW_GAME_BUTTON_WIDTH: f32 = 110.0;

/// Height of the info and "New game" buttons in design pixels.
pub const MIDLINE_BUTTON_HEIGHT: f32 = 26.0;

/// Land pile step: cards behind the front one stand this far right in design pixels.
pub const LAND_PILE_STEP_X: f32 = 7.0;

/// Land pile step: cards behind the front one stand this far up in design pixels.
pub const LAND_PILE_STEP_Y: f32 = 3.0;

/// Land pile of two: the back card stands this far right in design pixels, not lower.
pub const LAND_PAIR_STEP_X: f32 = 20.0;

/// Design centre of the question pill in landscape: above the own portrait.
pub const QUESTION_CENTRE_X: f32 = 640.0;

/// Design centre y of the question pill in landscape.
pub const QUESTION_CENTRE_Y: f32 = 529.0;

/// Design centre of the question pill in portrait: above the own portrait.
pub const PORTRAIT_QUESTION_CENTRE_X: f32 = 400.0;

/// Design centre y of the question pill in portrait.
pub const PORTRAIT_QUESTION_CENTRE_Y: f32 = 712.0;

/// Design width of the stack panel: its right edge is 22 from the board edge.
pub const STACK_WIDTH: f32 = 200.0;

/// Design top of the stack panel in landscape.
pub const STACK_TOP: f32 = 158.0;

/// Design height of one stack item.
pub const STACK_ITEM_HEIGHT: f32 = 54.0;

/// Design gap between stack items.
pub const STACK_ITEM_GAP: f32 = 6.0;

/// Design left edge of the stack panel in portrait, under the opponent portrait.
pub const PORTRAIT_STACK_X: f32 = 16.0;

/// Design top of the stack panel in portrait.
pub const PORTRAIT_STACK_TOP: f32 = 214.0;

/// Least design width of a list panel in landscape.
pub const LIST_WIDTH: f32 = 290.0;

/// Most design width of a list panel: a longer line wraps inside it.
pub const LIST_MAX_WIDTH: f32 = 560.0;

/// Design centre x of the middle list in landscape.
pub const LIST_CENTRE_X: f32 = 640.0;

/// Design centre y of the middle list in landscape.
pub const LIST_CENTRE_Y: f32 = 400.0;

/// Least design width of the small list beside a card.
pub const CARD_MENU_WIDTH: f32 = 290.0;

/// Design gap between a card and the small list beside it.
pub const CARD_MENU_GAP: f32 = 10.0;

/// Design width of one damage stepper pill (minus, amount, plus).
pub const DAMAGE_STEPPER_WIDTH: f32 = 104.0;

/// Design height of one damage stepper pill.
pub const DAMAGE_STEPPER_HEIGHT: f32 = 36.0;

/// Design gap between a portrait and its damage stepper pill (to its right).
pub const DAMAGE_STEPPER_PLAYER_GAP: f32 = 10.0;

/// Distance in design pixels that an attacker or blocker stands toward the middle.
pub const ATTACKER_LIFT: f32 = 24.0;

/// Attacker lift in landscape: smaller, so a fighting card covers no card of the other side that is
/// not in the fight.
pub const LANDSCAPE_ATTACKER_LIFT: f32 = 10.0;

/// Design height of the portrait quiet buttons: at a 390-wide window at least 40 px tall.
pub const PORTRAIT_QUIET_BUTTON_HEIGHT: f32 = 82.0;

/// Resting angle of a tapped card, clockwise, in degrees.
pub const TAPPED_CARD_DEG: f32 = 12.0;
