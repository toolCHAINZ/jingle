//! The arch info used by `Display` is process-global, so everything touching it lives in a
//! single test in its own binary, where no other test can swap it out concurrently.

use jingle_sleigh::context::SleighContextBuilder;
use jingle_sleigh::{IndirectVarNode, PcodeOperation, SleighArchInfo, VarNode};

#[test]
fn display_uses_global_arch_info() {
    let ghidra = std::env::var_os("GHIDRA_INSTALL_DIR")
        .expect("GHIDRA_INSTALL_DIR must be set to a Ghidra installation to run these tests");
    let builder = SleighContextBuilder::load_ghidra_installation(ghidra).unwrap();

    let esp = VarNode::new(0x20u64, 4u32, 4u32);
    let constant = VarNode::new(0x42u64, 1u32, VarNode::CONST_SPACE_INDEX);
    let bad_space = VarNode::new(0x10u64, 4u32, 1000u32);

    // Nothing set: raw space indices, but constants are always recognizable
    assert!(SleighArchInfo::global().is_none());
    assert_eq!(esp.to_string(), "4[32]:4");
    assert_eq!(constant.to_string(), "0x42:1");
    assert_eq!(
        IndirectVarNode::new(esp, 8, 3).to_string(),
        "*3[ 4[32]:4 ]:8"
    );

    // Building a context sets the global
    let x86 = builder.build("x86:LE:64:default").unwrap();
    let x86_info = x86.arch_info();
    assert_eq!(SleighArchInfo::global().as_ref(), Some(x86_info));
    assert_eq!(esp.to_string(), "ESP");
    assert_eq!(constant.to_string(), "0x42:1");
    for (vn, name) in x86_info.registers() {
        assert_eq!(vn.to_string(), name);
    }
    let ram = x86_info.varnode("ram", 0x10, 4).unwrap();
    assert_eq!(ram.to_string(), "[ram]0x10:4");
    let unique = x86_info.varnode("unique", 0x10, 4).unwrap();
    assert_eq!(unique.to_string(), "$U10:4");
    let indirect = IndirectVarNode::new(esp, 8, ram.space_index());
    assert_eq!(indirect.to_string(), "ram(ESP)");
    // A space unknown to the global arch falls back instead of making `to_string` panic
    assert_eq!(bad_space.to_string(), "1000[16]:4");

    // Displayed pcode can be parsed back
    let op = PcodeOperation::Copy {
        input: VarNode::new(0x1u64, 4u32, VarNode::CONST_SPACE_INDEX),
        output: esp,
    };
    assert_eq!(op.to_string(), "ESP = COPY 0x1:4");
    assert_eq!(x86.parse_pcode_listing(op.to_string()).unwrap(), vec![op]);

    // The most recently built context wins, and the choice can be overridden
    let mips = builder.build("MIPS:BE:32:default").unwrap();
    assert_eq!(SleighArchInfo::global().as_ref(), Some(mips.arch_info()));
    assert_ne!(esp.to_string(), "ESP");
    let mips_name = esp.to_string();

    // `display` picks an arch per value, without disturbing the global
    assert_eq!(
        format!(
            "{} {} {esp}",
            x86_info.display(&esp),
            mips.arch_info().display(&esp)
        ),
        format!("ESP {mips_name} {mips_name}")
    );

    // Scopes nest, and are restored on exit
    x86_info.scope(|| {
        assert_eq!(esp.to_string(), "ESP");
        mips.arch_info()
            .scope(|| assert_eq!(esp.to_string(), mips_name));
        assert_eq!(esp.to_string(), "ESP");
        assert_eq!(SleighArchInfo::current().as_ref(), Some(x86_info));
        assert_eq!(SleighArchInfo::global().as_ref(), Some(mips.arch_info()));
        // Other threads are unaffected
        let elsewhere = std::thread::scope(|s| s.spawn(|| esp.to_string()).join().unwrap());
        assert_eq!(elsewhere, mips_name);
    });
    assert_eq!(esp.to_string(), mips_name);

    // ...including when unwinding
    let unwound = std::panic::catch_unwind(|| x86_info.scope(|| panic!("expected by this test")));
    assert!(unwound.is_err());
    assert_eq!(esp.to_string(), mips_name);

    x86_info.set_global();
    assert_eq!(esp.to_string(), "ESP");
}
