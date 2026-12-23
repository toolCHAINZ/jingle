//! Lives in its own test binary because the arch info used by `Display` is process-global.

use jingle::analysis::cfg::CfgState;
use jingle::analysis::compound::state::CompoundState2;
use jingle::analysis::valuation::{ValuationState, Value};
use jingle::modeling::machine::cpu::concrete::ConcretePcodeAddress;
use jingle::sleigh::{SleighArchInfo, SleighEndianness, SpaceInfo, SpaceType, VarNode};

fn space(name: &str, index: usize, _type: SpaceType) -> SpaceInfo {
    SpaceInfo {
        name: name.to_string(),
        index,
        index_size_bytes: 8,
        word_size_bytes: 1,
        _type,
        endianness: SleighEndianness::Little,
    }
}

#[test]
fn global_arch_affects_display_but_not_model_ids() {
    let reg = VarNode::new(0x8u64, 8u32, 1u32);
    let arch = SleighArchInfo::new(
        "test".to_string(),
        std::iter::once((reg, "SP".to_string())),
        [
            space("const", 0, SpaceType::IPTR_CONSTANT),
            space("register", 1, SpaceType::IPTR_PROCESSOR),
        ]
        .into_iter(),
        1,
        vec![],
    );
    let state = CompoundState2 {
        s1: ConcretePcodeAddress::new(0x1000, 0),
        s2: ValuationState::new(arch.clone()),
    };
    let load = Value::load(Value::entry(reg), 8, 1);

    let id = state.model_id();
    assert_eq!(load.to_string(), "*[1]1[8]:8:8");

    arch.set_global();
    assert_eq!(load.to_string(), "*[register]SP:8");
    assert_eq!(state.model_id(), id);
}
