use frogmyr::relations;

relations! {
    object(Entity);
    player(Entity);
    candidate(Sym, Value, Value);
    event_arg(Sym, Value);
    pick_candidate(Sym, Entity, Entity);
    pick_match(Sym, Entity, Entity);
    card_type(Entity, Sym);
    color(Entity, Sym);
    in_zone(Entity, Sym, Entity);
    owner(Entity, Entity);
    priority(Entity);
    active(Entity);
    step(Sym);
    main_step(Sym);
    on_stack(Entity);
    stack_empty(Entity);
    land_play_available(Entity);
    has_designation(Entity, Sym);
    has_keyword(Entity, Sym);
    characteristic(Entity, Sym, Int);
    points_to(Entity, Sym, Entity);
    blocking(Entity, Entity);
    cost_change(Entity, Entity, Int, Int);
    has(Entity, Sym);
    subtype(Entity, Sym);
    supertype(Entity, Sym);
    waived(Sym, Value, Value, Sym);
    added(Value, Value, Sym);
    violates(Sym, Value, Value, Sym);
    source(Entity);
    source_of(Entity, Entity);
    controller(Entity, Entity);
    opponent(Entity, Entity);
    happened(Int, Int, Sym, Sym, Value);
    was(Int, Entity, Sym, Value);
    turn_number(Int);
    did_cast(Int, Int, Entity, Entity);
    did_play(Int, Int, Entity, Entity);
    did_attack(Int, Int, Entity);
    did_declare_blocker(Int, Int, Entity, Entity);
    did_put_into_graveyard(Int, Int, Entity, Sym);
    holds_0(Value, Value);
    holds_1(Value, Value);
    holds_2(Value, Value);
    holds_3(Value, Value);
    holds_4(Value, Value);
    holds_5(Value, Value);
    holds_6(Value, Value);
    holds_7(Value, Value);
    holds_8(Value, Value);
    holds_9(Value, Value);
    holds_10(Value, Value);
    holds_11(Value, Value);
    holds_12(Value, Value);
    holds_13(Value, Value);
    holds_14(Value, Value);
    holds_15(Value, Value);
    holds_16(Value, Value);
    holds_17(Value, Value);
    holds_18(Value, Value);
    holds_19(Value, Value);
    holds_20(Value, Value);
    holds_21(Value, Value);
    holds_22(Value, Value);
    holds_23(Value, Value);
    holds_24(Value, Value);
    holds_25(Value, Value);
    holds_26(Value, Value);
    holds_27(Value, Value);
    holds_28(Value, Value);
    holds_29(Value, Value);
    holds_30(Value, Value);
    holds_31(Value, Value);
    holds_32(Value, Value);
    holds_33(Value, Value);
    holds_34(Value, Value);
    holds_35(Value, Value);
    holds_36(Value, Value);
    holds_37(Value, Value);
    holds_38(Value, Value);
    holds_39(Value, Value);
    holds_40(Value, Value);
    holds_41(Value, Value);
    holds_42(Value, Value);
    holds_43(Value, Value);
    holds_44(Value, Value);
    holds_45(Value, Value);
    holds_46(Value, Value);
    holds_47(Value, Value);
    holds_48(Value, Value);
    holds_49(Value, Value);
    holds_50(Value, Value);
    holds_51(Value, Value);
    holds_52(Value, Value);
    holds_53(Value, Value);
    holds_54(Value, Value);
    holds_55(Value, Value);
    holds_56(Value, Value);
    holds_57(Value, Value);
    holds_58(Value, Value);
    holds_59(Value, Value);
    holds_60(Value, Value);
    holds_61(Value, Value);
    holds_62(Value, Value);
    holds_63(Value, Value);
}

#[cfg(test)]
mod tests {
    use frogmyr::Rel;
    use frogmyr::Value;

    use super::*;

    const DUMMY: Value = Value::Int(1);

    #[test]
    fn test_usage() {
        super::__frogmyr_relation_object!(1);
        assert_eq!(object(7), (Rel("object"), vec![Value::Entity(7)]));
        super::__frogmyr_relation_source!(1);
        assert_eq!(source(7), (Rel("source"), vec![Value::Entity(7)]));
        super::__frogmyr_relation_source_of!(2);
        assert_eq!(
            source_of(7, 8),
            (Rel("source_of"), vec![Value::Entity(7), Value::Entity(8)])
        );
        super::__frogmyr_relation_controller!(2);
        assert_eq!(
            controller(7, 8),
            (Rel("controller"), vec![Value::Entity(7), Value::Entity(8)])
        );
        super::__frogmyr_relation_opponent!(2);
        assert_eq!(
            opponent(7, 8),
            (Rel("opponent"), vec![Value::Entity(7), Value::Entity(8)])
        );
        super::__frogmyr_relation_candidate!(3);
        assert_eq!(
            candidate("s", DUMMY, DUMMY),
            (Rel("candidate"), vec![Value::Sym("s"), DUMMY, DUMMY])
        );
        super::__frogmyr_relation_event_arg!(2);
        assert_eq!(
            event_arg("amount", DUMMY),
            (Rel("event_arg"), vec![Value::Sym("amount"), DUMMY])
        );
        super::__frogmyr_relation_violates!(4);
        assert_eq!(
            violates("s", DUMMY, DUMMY, "s"),
            (
                Rel("violates"),
                vec![Value::Sym("s"), DUMMY, DUMMY, Value::Sym("s")]
            )
        );
        super::__frogmyr_relation_holds_0!(2);
        assert_eq!(holds_0(DUMMY, DUMMY), (Rel("holds_0"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_cost_change!(4);
        assert_eq!(
            cost_change(7, 8, 0, 1),
            (
                Rel("cost_change"),
                vec![
                    Value::Entity(7),
                    Value::Entity(8),
                    Value::Int(0),
                    Value::Int(1)
                ]
            )
        );
    }

    #[test]
    fn carrier_relations_carry_event_values() {
        super::__frogmyr_relation_candidate!(3);
        assert_eq!(
            candidate("s", DUMMY, DUMMY),
            (Rel("candidate"), vec![Value::Sym("s"), DUMMY, DUMMY])
        );
        super::__frogmyr_relation_waived!(4);
        assert_eq!(
            waived("s", DUMMY, DUMMY, "s"),
            (
                Rel("waived"),
                vec![Value::Sym("s"), DUMMY, DUMMY, Value::Sym("s")]
            )
        );
        super::__frogmyr_relation_added!(3);
        assert_eq!(
            added(DUMMY, DUMMY, "s"),
            (Rel("added"), vec![DUMMY, DUMMY, Value::Sym("s")])
        );
        super::__frogmyr_relation_violates!(4);
        assert_eq!(
            violates("s", DUMMY, DUMMY, "s"),
            (
                Rel("violates"),
                vec![Value::Sym("s"), DUMMY, DUMMY, Value::Sym("s")]
            )
        );
    }

    #[test]
    fn state_relations_cover_the_schema_0() {
        super::__frogmyr_relation_object!(1);
        assert_eq!(object(7), (Rel("object"), vec![Value::Entity(7)]));
        super::__frogmyr_relation_player!(1);
        assert_eq!(player(7), (Rel("player"), vec![Value::Entity(7)]));
        super::__frogmyr_relation_card_type!(2);
        assert_eq!(
            card_type(7, "s"),
            (Rel("card_type"), vec![Value::Entity(7), Value::Sym("s")])
        );
        super::__frogmyr_relation_color!(2);
        assert_eq!(
            color(7, "Black"),
            (Rel("color"), vec![Value::Entity(7), Value::Sym("Black")])
        );
        super::__frogmyr_relation_in_zone!(3);
        assert_eq!(
            in_zone(7, "s", 7),
            (
                Rel("in_zone"),
                vec![Value::Entity(7), Value::Sym("s"), Value::Entity(7)]
            )
        );
        super::__frogmyr_relation_owner!(2);
        assert_eq!(
            owner(7, 7),
            (Rel("owner"), vec![Value::Entity(7), Value::Entity(7)])
        );
        super::__frogmyr_relation_priority!(1);
        assert_eq!(priority(7), (Rel("priority"), vec![Value::Entity(7)]));
        super::__frogmyr_relation_active!(1);
        assert_eq!(active(7), (Rel("active"), vec![Value::Entity(7)]));
        super::__frogmyr_relation_step!(1);
        assert_eq!(step("s"), (Rel("step"), vec![Value::Sym("s")]));
    }

    #[test]
    fn state_relations_cover_the_schema_8() {
        super::__frogmyr_relation_main_step!(1);
        assert_eq!(main_step("s"), (Rel("main_step"), vec![Value::Sym("s")]));
        super::__frogmyr_relation_on_stack!(1);
        assert_eq!(on_stack(7), (Rel("on_stack"), vec![Value::Entity(7)]));
        super::__frogmyr_relation_stack_empty!(1);
        assert_eq!(stack_empty(7), (Rel("stack_empty"), vec![Value::Entity(7)]));
        super::__frogmyr_relation_land_play_available!(1);
        assert_eq!(
            land_play_available(7),
            (Rel("land_play_available"), vec![Value::Entity(7)])
        );
        super::__frogmyr_relation_has_keyword!(2);
        assert_eq!(
            has_keyword(7, "s"),
            (Rel("has_keyword"), vec![Value::Entity(7), Value::Sym("s")])
        );
        super::__frogmyr_relation_characteristic!(3);
        assert_eq!(
            characteristic(7, "s", 1),
            (
                Rel("characteristic"),
                vec![Value::Entity(7), Value::Sym("s"), Value::Int(1)]
            )
        );
        super::__frogmyr_relation_points_to!(3);
        assert_eq!(
            points_to(7, "s", 7),
            (
                Rel("points_to"),
                vec![Value::Entity(7), Value::Sym("s"), Value::Entity(7)]
            )
        );
        super::__frogmyr_relation_blocking!(2);
        assert_eq!(
            blocking(7, 8),
            (Rel("blocking"), vec![Value::Entity(7), Value::Entity(8)])
        );
        super::__frogmyr_relation_has!(2);
        assert_eq!(
            has(7, "s"),
            (Rel("has"), vec![Value::Entity(7), Value::Sym("s")])
        );
        super::__frogmyr_relation_subtype!(2);
        assert_eq!(
            subtype(7, "205.3m/human"),
            (
                Rel("subtype"),
                vec![Value::Entity(7), Value::Sym("205.3m/human")]
            )
        );
        super::__frogmyr_relation_supertype!(2);
        assert_eq!(
            supertype(7, "Legendary"),
            (
                Rel("supertype"),
                vec![Value::Entity(7), Value::Sym("Legendary")]
            )
        );
    }

    #[test]
    fn holds_relations_cover_indices_0_to_7() {
        super::__frogmyr_relation_holds_0!(2);
        assert_eq!(holds_0(DUMMY, DUMMY), (Rel("holds_0"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_holds_1!(2);
        assert_eq!(holds_1(DUMMY, DUMMY), (Rel("holds_1"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_holds_2!(2);
        assert_eq!(holds_2(DUMMY, DUMMY), (Rel("holds_2"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_holds_3!(2);
        assert_eq!(holds_3(DUMMY, DUMMY), (Rel("holds_3"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_holds_4!(2);
        assert_eq!(holds_4(DUMMY, DUMMY), (Rel("holds_4"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_holds_5!(2);
        assert_eq!(holds_5(DUMMY, DUMMY), (Rel("holds_5"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_holds_6!(2);
        assert_eq!(holds_6(DUMMY, DUMMY), (Rel("holds_6"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_holds_7!(2);
        assert_eq!(holds_7(DUMMY, DUMMY), (Rel("holds_7"), vec![DUMMY, DUMMY]));
    }

    #[test]
    fn holds_relations_cover_indices_8_to_15() {
        super::__frogmyr_relation_holds_8!(2);
        assert_eq!(holds_8(DUMMY, DUMMY), (Rel("holds_8"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_holds_9!(2);
        assert_eq!(holds_9(DUMMY, DUMMY), (Rel("holds_9"), vec![DUMMY, DUMMY]));
        super::__frogmyr_relation_holds_10!(2);
        assert_eq!(
            holds_10(DUMMY, DUMMY),
            (Rel("holds_10"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_11!(2);
        assert_eq!(
            holds_11(DUMMY, DUMMY),
            (Rel("holds_11"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_12!(2);
        assert_eq!(
            holds_12(DUMMY, DUMMY),
            (Rel("holds_12"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_13!(2);
        assert_eq!(
            holds_13(DUMMY, DUMMY),
            (Rel("holds_13"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_14!(2);
        assert_eq!(
            holds_14(DUMMY, DUMMY),
            (Rel("holds_14"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_15!(2);
        assert_eq!(
            holds_15(DUMMY, DUMMY),
            (Rel("holds_15"), vec![DUMMY, DUMMY])
        );
    }

    #[test]
    fn holds_relations_cover_indices_16_to_23() {
        super::__frogmyr_relation_holds_16!(2);
        assert_eq!(
            holds_16(DUMMY, DUMMY),
            (Rel("holds_16"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_17!(2);
        assert_eq!(
            holds_17(DUMMY, DUMMY),
            (Rel("holds_17"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_18!(2);
        assert_eq!(
            holds_18(DUMMY, DUMMY),
            (Rel("holds_18"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_19!(2);
        assert_eq!(
            holds_19(DUMMY, DUMMY),
            (Rel("holds_19"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_20!(2);
        assert_eq!(
            holds_20(DUMMY, DUMMY),
            (Rel("holds_20"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_21!(2);
        assert_eq!(
            holds_21(DUMMY, DUMMY),
            (Rel("holds_21"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_22!(2);
        assert_eq!(
            holds_22(DUMMY, DUMMY),
            (Rel("holds_22"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_23!(2);
        assert_eq!(
            holds_23(DUMMY, DUMMY),
            (Rel("holds_23"), vec![DUMMY, DUMMY])
        );
    }

    #[test]
    fn holds_relations_cover_indices_24_to_31() {
        super::__frogmyr_relation_holds_24!(2);
        assert_eq!(
            holds_24(DUMMY, DUMMY),
            (Rel("holds_24"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_25!(2);
        assert_eq!(
            holds_25(DUMMY, DUMMY),
            (Rel("holds_25"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_26!(2);
        assert_eq!(
            holds_26(DUMMY, DUMMY),
            (Rel("holds_26"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_27!(2);
        assert_eq!(
            holds_27(DUMMY, DUMMY),
            (Rel("holds_27"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_28!(2);
        assert_eq!(
            holds_28(DUMMY, DUMMY),
            (Rel("holds_28"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_29!(2);
        assert_eq!(
            holds_29(DUMMY, DUMMY),
            (Rel("holds_29"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_30!(2);
        assert_eq!(
            holds_30(DUMMY, DUMMY),
            (Rel("holds_30"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_31!(2);
        assert_eq!(
            holds_31(DUMMY, DUMMY),
            (Rel("holds_31"), vec![DUMMY, DUMMY])
        );
    }

    #[test]
    fn holds_relations_cover_indices_32_to_39() {
        super::__frogmyr_relation_holds_32!(2);
        assert_eq!(
            holds_32(DUMMY, DUMMY),
            (Rel("holds_32"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_33!(2);
        assert_eq!(
            holds_33(DUMMY, DUMMY),
            (Rel("holds_33"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_34!(2);
        assert_eq!(
            holds_34(DUMMY, DUMMY),
            (Rel("holds_34"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_35!(2);
        assert_eq!(
            holds_35(DUMMY, DUMMY),
            (Rel("holds_35"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_36!(2);
        assert_eq!(
            holds_36(DUMMY, DUMMY),
            (Rel("holds_36"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_37!(2);
        assert_eq!(
            holds_37(DUMMY, DUMMY),
            (Rel("holds_37"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_38!(2);
        assert_eq!(
            holds_38(DUMMY, DUMMY),
            (Rel("holds_38"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_39!(2);
        assert_eq!(
            holds_39(DUMMY, DUMMY),
            (Rel("holds_39"), vec![DUMMY, DUMMY])
        );
    }

    #[test]
    fn holds_relations_cover_indices_40_to_47() {
        super::__frogmyr_relation_holds_40!(2);
        assert_eq!(
            holds_40(DUMMY, DUMMY),
            (Rel("holds_40"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_41!(2);
        assert_eq!(
            holds_41(DUMMY, DUMMY),
            (Rel("holds_41"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_42!(2);
        assert_eq!(
            holds_42(DUMMY, DUMMY),
            (Rel("holds_42"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_43!(2);
        assert_eq!(
            holds_43(DUMMY, DUMMY),
            (Rel("holds_43"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_44!(2);
        assert_eq!(
            holds_44(DUMMY, DUMMY),
            (Rel("holds_44"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_45!(2);
        assert_eq!(
            holds_45(DUMMY, DUMMY),
            (Rel("holds_45"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_46!(2);
        assert_eq!(
            holds_46(DUMMY, DUMMY),
            (Rel("holds_46"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_47!(2);
        assert_eq!(
            holds_47(DUMMY, DUMMY),
            (Rel("holds_47"), vec![DUMMY, DUMMY])
        );
    }

    #[test]
    fn holds_relations_cover_indices_48_to_55() {
        super::__frogmyr_relation_holds_48!(2);
        assert_eq!(
            holds_48(DUMMY, DUMMY),
            (Rel("holds_48"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_49!(2);
        assert_eq!(
            holds_49(DUMMY, DUMMY),
            (Rel("holds_49"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_50!(2);
        assert_eq!(
            holds_50(DUMMY, DUMMY),
            (Rel("holds_50"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_51!(2);
        assert_eq!(
            holds_51(DUMMY, DUMMY),
            (Rel("holds_51"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_52!(2);
        assert_eq!(
            holds_52(DUMMY, DUMMY),
            (Rel("holds_52"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_53!(2);
        assert_eq!(
            holds_53(DUMMY, DUMMY),
            (Rel("holds_53"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_54!(2);
        assert_eq!(
            holds_54(DUMMY, DUMMY),
            (Rel("holds_54"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_55!(2);
        assert_eq!(
            holds_55(DUMMY, DUMMY),
            (Rel("holds_55"), vec![DUMMY, DUMMY])
        );
    }

    #[test]
    fn holds_relations_cover_indices_56_to_63() {
        super::__frogmyr_relation_holds_56!(2);
        assert_eq!(
            holds_56(DUMMY, DUMMY),
            (Rel("holds_56"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_57!(2);
        assert_eq!(
            holds_57(DUMMY, DUMMY),
            (Rel("holds_57"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_58!(2);
        assert_eq!(
            holds_58(DUMMY, DUMMY),
            (Rel("holds_58"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_59!(2);
        assert_eq!(
            holds_59(DUMMY, DUMMY),
            (Rel("holds_59"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_60!(2);
        assert_eq!(
            holds_60(DUMMY, DUMMY),
            (Rel("holds_60"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_61!(2);
        assert_eq!(
            holds_61(DUMMY, DUMMY),
            (Rel("holds_61"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_62!(2);
        assert_eq!(
            holds_62(DUMMY, DUMMY),
            (Rel("holds_62"), vec![DUMMY, DUMMY])
        );
        super::__frogmyr_relation_holds_63!(2);
        assert_eq!(
            holds_63(DUMMY, DUMMY),
            (Rel("holds_63"), vec![DUMMY, DUMMY])
        );
    }
}
