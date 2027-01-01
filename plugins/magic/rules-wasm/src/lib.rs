verdigris_plugin::wasm_rules! {
    game: magic_engine::Game;
    "119.3" => magic_rules::comprehensive_rules::r119_3_life_loss::r119_3_life_loss,
    "120.3c" =>
        magic_rules::comprehensive_rules::r120_3c_damage_to_a_planeswalker::r120_3c_damage_to_a_planeswalker,
    "507.1" => magic_rules::comprehensive_rules::r507_1_choose_defending_player::r507_1_choose_defending_player,
    "701.17a" => magic_rules::comprehensive_rules::r701_17a_mill::r701_17a_mill,
    "701.26a" => magic_rules::comprehensive_rules::r701_26a_tap::r701_26a_tap,
    "701.26b" => magic_rules::comprehensive_rules::r701_26b_untap::r701_26b_untap,
    "704.5a" => magic_rules::comprehensive_rules::r704_5a_zero_life::r704_5a_zero_life,
    "704.5c" => magic_rules::comprehensive_rules::r704_5c_poison::r704_5c_poison,
    "704.5f" => magic_rules::comprehensive_rules::r704_5f_zero_toughness::r704_5f_zero_toughness,
    "704.5i" => magic_rules::comprehensive_rules::r704_5i_zero_loyalty::r704_5i_zero_loyalty,
    "704.5j" => magic_rules::comprehensive_rules::r704_5j_legend_rule::r704_5j_legend_rule,
    "704.5k" => magic_rules::comprehensive_rules::r704_5k_world_rule::r704_5k_world_rule,
}
