use crate::plugins;

pub fn read_guest(
    caller: &mut wasmi::Caller<'_, plugins::HostData<'_, '_, '_>>,
    params: &[wasmi::Val],
) -> Result<(), wasmi::Error> {
    let word = |index: usize| -> Result<u32, wasmi::Error> {
        match params.get(index) {
            Some(wasmi::Val::I32(value)) => Ok(u32::try_from(*value).unwrap_or_default()),
            _ => Err(wasmi::Error::new("the guest read has bad parameters")),
        }
    };
    let (question_ptr, question_len, result_ptr) = (word(0)?, word(1)?, word(2)?);
    let memory = caller
        .get_export("memory")
        .and_then(wasmi::Extern::into_memory)
        .ok_or_else(|| wasmi::Error::new("the guest exports no memory"))?;
    let question_len_usize =
        usize::try_from(question_len).map_err(|_| wasmi::Error::new("the read is too large"))?;
    let mut question = vec![0_u8; question_len_usize];
    memory
        .read(
            &*caller,
            usize::try_from(question_ptr).unwrap_or_default(),
            &mut question,
        )
        .map_err(|error| wasmi::Error::new(format!("reading the guest question: {error}")))?;
    let rule_name = caller.data().rule.clone();
    let refused = || Err(format!("{rule_name} wasm rule: it may not read the game"));
    let answered = caller.data_mut().reads.as_mut().map_or_else(refused, |reads| {
        reads.answer_question(&rule_name, &question)
    });
    let (discriminant, payload) = match answered {
        Ok(bytes) => (0_u32, bytes),
        Err(message) => (1_u32, message.into_bytes()),
    };
    let payload_len =
        u32::try_from(payload.len()).map_err(|_| wasmi::Error::new("the answer is too large"))?;
    let realloc = caller
        .get_export("cabi_realloc")
        .and_then(wasmi::Extern::into_func)
        .ok_or_else(|| wasmi::Error::new("the guest exports no cabi_realloc"))?;
    let mut allocated = [wasmi::Val::I32(0)];
    realloc
        .call(
            &mut *caller,
            &[
                wasmi::Val::I32(0),
                wasmi::Val::I32(0),
                wasmi::Val::I32(1),
                wasmi::Val::I32(i32::try_from(payload_len).unwrap_or(i32::MAX)),
            ],
            &mut allocated,
        )
        .map_err(|error| wasmi::Error::new(format!("allocating the answer: {error}")))?;
    let payload_ptr = match allocated.first() {
        Some(wasmi::Val::I32(value)) => u32::try_from(*value).unwrap_or_default(),
        _ => return Err(wasmi::Error::new("the guest returned a bad pointer")),
    };
    memory
        .write(
            &mut *caller,
            usize::try_from(payload_ptr).unwrap_or_default(),
            &payload,
        )
        .map_err(|error| wasmi::Error::new(format!("writing the answer: {error}")))?;
    let mut result = Vec::with_capacity(12);
    result.extend_from_slice(&discriminant.to_le_bytes());
    result.extend_from_slice(&payload_ptr.to_le_bytes());
    result.extend_from_slice(&payload_len.to_le_bytes());
    memory
        .write(
            &mut *caller,
            usize::try_from(result_ptr).unwrap_or_default(),
            &result,
        )
        .map_err(|error| wasmi::Error::new(format!("writing the read result: {error}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::plugins;

    use super::read_guest;

    #[test]
    fn test_usage() {
        let engine = wasmi::Engine::default();
        let data = plugins::HostData {
            limits: wasmi::StoreLimits::default(),
            rule: String::from("704.5a"),
            reads: None,
        };
        let mut store = wasmi::Store::new(&engine, data);
        let func = wasmi::Func::new(
            &mut store,
            wasmi::FuncType::new([], []),
            |mut caller, _params, _results| {
                let refused = read_guest(&mut caller, &[]).unwrap_err().to_string();
                assert!(refused.contains("bad parameters"), "{refused}");
                Ok(())
            },
        );
        assert!(func.call(&mut store, &[], &mut []).is_ok());
    }
}
