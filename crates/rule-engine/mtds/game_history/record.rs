use crate::history;
use crate::rules;

pub fn record(
    history: &mut history::GameHistory,
    turn: u32,
    event: rules::EventId,
    args: &[(rules::ArgId, rules::ArgValue)],
) -> u32 {
    let seq = history.next_seq;
    history.next_seq = history.next_seq.wrapping_add(1);
    for (arg, value) in args {
        let values: Vec<frogmyr::Value> = match value {
            rules::ArgValue::Entity(entity) => vec![frogmyr::Value::Entity(entity.to_bits())],
            rules::ArgValue::Entities(entities) => {
                entities.iter().map(|entity| frogmyr::Value::Entity(entity.to_bits())).collect()
            }
            rules::ArgValue::Player(player) => vec![frogmyr::Value::Entity(player.to_bits())],
            rules::ArgValue::ObjectOrPlayer(found) => {
                vec![frogmyr::Value::Entity(found.entity().to_bits())]
            }
            rules::ArgValue::Amount(amount) => vec![frogmyr::Value::Int(i64::from(*amount))],
            rules::ArgValue::Event(id) => vec![frogmyr::Value::Sym(**id)],
            rules::ArgValue::Counter(kind) => vec![frogmyr::Value::Sym(**kind)],
        };
        for value in values {
            history.happened_rows.push(history::HappenedRow {
                turn,
                seq,
                event: *event,
                arg: **arg,
                value,
            });
        }
    }
    seq
}

#[cfg(test)]
mod tests {
    use crate::history;
    use crate::rules;

    use super::record;

    #[test]
    fn test_usage() {
        let mut history = history::GameHistory::default();
        let seq = record(
            &mut history,
            2,
            rules::EventId("305.1/play"),
            &[(rules::ArgId("player"), rules::ArgValue::Amount(1))],
        );
        assert_eq!(seq, 0);
        assert_eq!(history.happened_rows.len(), 1);
        assert_eq!(history.happened_rows[0].turn, 2);
        assert_eq!(history.happened_rows[0].value, frogmyr::Value::Int(1));
        assert_eq!(history.next_seq, 1);
    }
}
