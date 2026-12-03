# REA Evidence manifest

Tracked index for exported REA Evidence. Complete raw bundles are stored under the ignored, workspace-durable `runtime-data/evidence/` directory; do not add their contents to Git. SHA-256 is over each complete bundle file.

## Bundle inventory

| Bundle | Records | Bytes | SHA-256 | Source session date | Status |
|---|---:|---:|---|---|---|
| `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | 54 | 6803331 | `117bd6672ddaeaaa2fb4fcfbe369977ba9879514ced6e67b37d54d046432aeb1` | 20261105 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261105-save-path.evidence.json` | 13 | 3552378 | `613e75eb1939d4217115271f60605182f3a88489bd3e25e1700bc174d584d9ad` | 20261105 | durable, ignored; 5 new IDs and 8 previously indexed records |
| `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | 36 | 11124790 | `981e67fbe2a758953545dc8068b3a983a7b6327b10fb1ad0d022c2295c54190f` | 20261105 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | 20 | 1161046 | `d4a691a3cc4e4fed4e6cbe5141470f3b8c5bdacd5ae66e738309f54282025873` | 20261106 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | 10 | 405437 | `f4fbb4d0a31365848f2b195dc903a35bc1c081a4e1ee101fbe0bbfec434f1054` | 20261106 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261106-index-observations.evidence.json` | 3 | 12371 | `7687ff02bec491445bb4563f578a0b366d20da40c37c02ebd1a7b4695e03a3ad` | 20261106 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261106-nextwork.evidence.json` | 2 | 8373 | `7fb4af94448421398a60f35733deb913d5178e4db96f2d3a8d209a6d9deda8b1` | 20261106 | durable, duplicate subset of index observations |
| `runtime-data/evidence/septerra-rea-session-20261106-text-record.evidence.json` | 1 | 4284 | `c9c72f340e66d54b9c7ffe081a5be96f3c675b65c2fd60204e61c270c4d80c92` | 20261106 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | 59 | 12843961 | `b16bfdc40dfad6bb9143430ea44be2112cbfffd35a16875dd6d102648409686c` | 20261106 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261106-combat-action.evidence.json` | 29 | 4897205 | `8e6a166488097a040c6ae98140290147cf24877ca0cca77e03495e5cfa70cf1a` | 20261106 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261106-controls-design.evidence.json` | 4 | 63076 | `99b8cc48b817b408a9ff5f5a52d32b0bbe6b83ce50e042c95063c58993f94a22` | 20261106 | durable, ignored; 3 new IDs and 1 re-exported record |
| `runtime-data/evidence/septerra-rea-session-20261106-combat-pause-followup.evidence.json` | 6 | 46067 | `421cf4a999ee6ad9f848f14fd81e6e0b2f3aab303c32df7b6e8123a50b23729a` | 20261106 | durable, ignored; 2 new IDs and 4 re-exported records |
| `runtime-data/evidence/septerra-rea-session-20261117-hotkeys.evidence.json` | 1 | 4777 | `b2eb262a99b7fcfb792f86ae1e90e6cdb3243e0694bb3dce27518e93830daf9f` | 20261117 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261119-combat-pause.evidence.json` | 4 | 291666 | `941c0affbea9566df2f88d5f4ebae93aefecd7acd0a170cd6914ec660bdc158b` | 20261119 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261128-hotkeys-recheck.evidence.json` | 1 | 4777 | `b2eb262a99b7fcfb792f86ae1e90e6cdb3243e0694bb3dce27518e93830daf9f` | 20261128 | durable, ignored; byte-identical re-export, same Evidence ID as 20261117 |
| `runtime-data/evidence/septerra-rea-session-20261202-combat-followup.evidence.json` | 4 | 34214 | `d82991509191c49b5c10396a9ba1b2643aaeb80ce20663ba0fcf3c0c08358e51` | 20261202 | durable, ignored |
| `runtime-data/evidence/septerra-rea-session-20261203-hotkeys-recheck.evidence.json` | 1 | 7626 | `02a5c2cd1cef8f73f446639d8a4522b1af8929a06069894daceb6de248905bb5` | 20261203 | durable, ignored |

## Evidence ID index

Each row resolves an exported Evidence ID to its complete bundle, operation, and native procedure when recorded. The artifact SHA-256 is the target identity; export bundle SHA-256 is in the inventory above.

| Evidence ID | Bundle | Operation / record type | Procedure | Confidence | Target SHA-256 |
|---|---|---|---|---|---|
| `ev_4e56e6d7e8969d93805e94d9abfd74d26494dd45e7d3a18837832a3276b00af4` | `runtime-data/evidence/septerra-rea-session-20261202-combat-followup.evidence.json` | `procedure_callers` | 0x42ad30 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_4e67a9ace43d91bd90748c1a5c712490d61da2c57987db18e1a10c3e874e9c7f` | `runtime-data/evidence/septerra-rea-session-20261202-combat-followup.evidence.json` | `procedure_pseudo_code` | 0x42eb30 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_6336dfab588b857a05ad35ad8123f1282339667c516aa0357f9fe52b13e84760` | `runtime-data/evidence/septerra-rea-session-20261202-combat-followup.evidence.json` | `procedure_pseudo_code` | 0x42ad30 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_9d74b100e8abfa7c1ef11bd069b4ebc037976dccb04c5b67359c55e82c8cfa2d` | `runtime-data/evidence/septerra-rea-session-20261202-combat-followup.evidence.json` | `procedure_pseudo_code` | 0x42ee90 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_02c2ab931315d7b6cdda6ee666a0f9ec53e1ff8867aa2590fccce94c91357128` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_041e378cf35d2cfaae9f3eb1e7e32e1ea7142f26352f444bda5b2285850a30aa` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x40f000 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_04757f8b86f2fe8aad42d3c08e8b2a9abad13ec2ee908654c80ca3ffefe6799a` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_004346b0 @ 0x4346b0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_05877077d66536a594141a6331af86aa3807d47264f7d2fb2da999f28c5c0d8c` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00445460 @ 0x445460 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_06f9fe497ef12e39620e337498b585d08c06d84abebd34c4ad1bef207a0e5d91` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x40fdf0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_0bb63e7ccfdf0ca21a3defbee40fee556531d82eca7c050b97639f466d571ffe` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x4346b0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_0c9fb9dbe9e21f9631d8ccea1adeec4e20157d661e2e2f41260e49d5baea008d` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_0dec7d921a2caa913ca6ebbbdada05019129be9a5a2efb66a48921830927021d` | `runtime-data/evidence/septerra-rea-session-20261119-combat-pause.evidence.json` | `inspect_analysis_view` | 0x439b40 pseudocode | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_148ccb46f5f6610fb2cbda48ebe4babb5205054763b5f81227ddbef3210d2caa` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0043abf0 @ 0x43abf0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_15104bd492b72f9eef4a2e3dfe5e97ccbbcb75a227ddb3aff830dd96dbeba98e` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x432120 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_17b6e358371a18920f32c4e42418732d12a8fdf6059d701bca33af375ff4b2a0` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_00432540 @ 0x432540 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_1d10628449b67e55f6d4003554fb8b23edcb2fcf0b6d0824003ad089624c72a8` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_1d86cd807663f1ecb82e695796551d655dcdf1170bc5cc196d4f797c655f55da` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_1e1687ae5f19e83c01237b7d3fe374a49deb6cf57a9036c93019830a1cbddc0a` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_1fd71c85bee54b34af32e860f4323aa68ad21503e77bc59cf09ffecc96b93594` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2113f250551a253919a8cc8a5ab0f4b1558d634b9c13425605c928e20de74001` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x431f50 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2175ae2422a1712204700cb8789f91ab17f22d49786d48f429012f7f0574c53b` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_22613f866aca550fa949cf04ed9e023f97fb689e69d7debb5ec993633de56962` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2448449312c7560a04c81e338f630f532ba84091510a21c7f58088fb612bc5a9` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00432870 @ 0x432870 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_244f21a9c6809cb408cb93fcc8fa5e9c4589f6954f7b3460d177ff6a7eb89967` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_260228d4ce58d4a4cb18438690af0800c78736366ab517b271fb54c7aa033bdb` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0040f000 @ 0x40f000 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_271ca86904263fbe7efa3bc07006e973c93ffb59cedbad3c61bb33724f2b9e3e` | `runtime-data/evidence/septerra-rea-session-20261119-combat-pause.evidence.json` | `analyze_function` | FUN_00439b40 @ 0x439b40 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_292f1c20a39cff1817db19f886a6893ed901b20078e67f352d35076894c6eb74` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0040d420 @ 0x40d420 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_29913751cf5614ab0e027808e7f15c845e38f6348679643a8bc0caa125fc879c` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_29d1987d75609285345d9824695632cc7048193eae874cfe2d80688cfe02e011` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2a37420fdb35913581f289865c58971e23a143d20edc1b8cca1d5f612052bf89` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x43d320 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2a5aff94decdf4f1e53bbd88d91d0de3ec3803c9aefea3f455849f3857799b2e` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2f3af71d14541173ce73bb66453f597becd9bfa20a01c77c992bbe795e50617a` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_30770bd694503ffa674d7fa90556292ff3e321b0e541d1808ed894577f7a911e` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00445c80 @ 0x445c80 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_312b6878632971fe407ed9ff1ef0477c503e72e1c605527b0760962fb33b3258` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00432600 @ 0x432600 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_32f033db655229513bd255237b4a28e97d4bcd5cef57e3d0ac745f132755dc8d` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x43d190 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_363ea81c098507d7bf18f3cb088537ee70efb0d6e2fbf020bbb1770ac485ecde` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x4324b0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_372f55ad8c4e0852ab0fdfebc0ffa855788c677eec0e95917a15d7651b21bbf9` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_3ae1b39a573f6f8d3666331f1eb6b2717ef2c578dce774713a3a8272a3779650` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_00424a00 @ 0x424a00 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_3cf898a87cc7e2dec8a973a4b832d0ebb0b64582f4e6162bace938abc93d9f1e` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_3fe9170db6be6077a5e8c6e49f54134f9b8af84d47750e01b9ed665965d190b1` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_4205c221915bb65097b86163164317f3e00b2b00660c49c834ad1399353e5f4f` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `analyze_function` | FUN_00446520 @ 0x446520 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_428d7aeeeab488c73e8c99d7e21e01c3157932dbd56559c9bb82cf19ed57da50` | `runtime-data/evidence/septerra-rea-session-20261117-hotkeys.evidence.json` | `read_bytes` | 0x4a43f8 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_45edf27bde81f78b04a5998c4742644a701a32f2d1e8806d276d6d1b64c63bb4` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00445c80 @ 0x445c80 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_460e0028e713133ed241daeae5fd8beb6f801411247abaa724106266eca9386d` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_48fc0b0de7659e60f22f9639ec99708fcb885003182569c106a6accaec40114d` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_4b4e251065934b73ca715ee95f094633db75c408c82679388d59c01080127db9` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_4e181de951b70a6c07005406fa21c5bb50896cd82455269d370bd9a37c914f40` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_5130b2421a54db23d5adf8797dfe120d018c2c4e7f01309d9bf5d518fce9291c` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x40f5a0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_51312a6546473e1a1ea153945213c281ad4265a88a735d603b64a53932f7f647` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0040fdf0 @ 0x40fdf0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_5407d163f5e75b3d02454d28fff39d0238e335093ea8320fb85710d6e1714ade` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_00431f50 @ 0x431f50 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_55e2ab350f449559f568b36d82921fd0ee91f99ebe6d4f709e63d04af097cf8f` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x43abf0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_5ce7cb215f007562ec2a43ba6836f450e40b2b3bff1431687d127f7734841b1b` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `analyze_function` | FUN_00446040 @ 0x446040 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_5e0217d80ebbfcd06f0c1b6dbffbde22256d5f5765b36c341537d511ab8c0dcb` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_5f9716287c68f8a5e73ca3c72ac15b479672bc065535a89d109196e10ed85b51` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_64f578bf3c0a3ae42d85ce1602ffc8a5c8fe7bf2cff8d98d55658d9993325596` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_68dab06463e93275326f7c4bcbd627612eb718c25b6d2ab12b77f22188766d5b` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_69e55d9799aac8689196d48f3573000e031662e573cc36a008418db6bd62d23e` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_6c01670e07d458e1063a4d01bef2136d33be847c4bf3d9c9c7911dc00956ad09` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0043d190 @ 0x43d190 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_6d3f57a4bda8bb9542502c86d9d96e2387d9258d32c644e56df56d4754dec07b` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0043d320 @ 0x43d320 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_6e0d66d1d648aebcbcfeae62edf21644c84c8bd47692a30cdf183a4bb041264a` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_6fb75a2a6aa5c165f135eb403e538d6c7bd67ba0fb22e303e73eaccb50f770f4` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00445460 @ 0x445460 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_70e9e8f74a323264462116c569aeb6fbddc4e4873a73b253cea4f1ae70bf6f3d` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x40d1d0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_71e22a0a348f7b19086ff312c125471c276505cf1814880a0038f2357e3ff7a3` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_72b869ed5ce178f0a73ecc31bf5024afae1e42d2efae81a17f66e527b11f1fea` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_72f02d2a932048cf774911b7b2ebf614a8ed7ad811565fc09db3d81058bd1bb9` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_73353c5d8d6a0bcb46189d2b0e4f3daef2c1967afcc5cd5af4eecf32e82e6ac1` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00412b80 @ 0x412b80 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_73616167007954ae8748756f54f797ae8fd276f640be705aba77de1659f79ea8` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_74779676c9ccf5287d72434f594128ea2b15c6839f7823e3a32bd6a1b7d25958` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_75c0ae71e6a1c606a1c99caff59088fda6f5af10ba55135d5686a14f6195d994` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_782b37b5b7df8e398145be9e82bc7f5a9145bfea1245f6c8093acf978336279f` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x432540 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_804b33476dbee25ba82dc432a9ce645cc998232d4d0a4643bfe5e3e80be48dbc` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x40d420 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_80bcbeede743e46c229522a00efeb5d73bce2bd25dd639f19b7d780ad09cd353` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_865abc4eae0529feeaa10beed79e119b9ca88f8bf2cd76fb616feea804b4e404` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_004324b0 @ 0x4324b0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_86fc2e49aba83c2d8cd268b66eaea46bc4827caacdf05660dc808a9971dc16e6` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_890a474a88cf6fae98d000a0af731d3a2e0570556c259a40437b8f590ef9e282` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x424bf0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_8a65c951e869d6bd04cbfd53e1e52c19e587c0c95829039145141d87340d5e0a` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_8d52eb1e3e966c11b1b8b02a9ca0739024a996e3c02450ce4f6e3504c8819360` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_8f2eaf7b86a9eef16be42dbe80bdba73d8ce780909e5ac858ff1e95bf7f268c7` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x40e2a0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_90a03679a33b8f907148377c18e5f24b7f1edb359b236a6b4611213dde4cb7b2` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_91a39fed842ebe5767460aa0fa5640fa5c43506302486444921ebdffb5adc42d` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_922b2fc09332d00e404cae94c8f7c50030b2a11a7a3580f3651a715315d8f06c` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_00424bf0 @ 0x424bf0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_92d2a01b9b7dfeaa8c05c117b86ece58d8f4403b32d40cf3bb6693f7779b6e2f` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_9336e21f2af6bef37e81e420cbf2593ebebf010d36e07e258483db26ddfff9da` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00432870 @ 0x432870 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_95fbaa521b4e63968924c1b68dbb0215f2328d1dacf46ddfa5768168438d0063` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_9b44ebaef4d9806858359aaaf731617277d7d8c9b6d3b513ff911aec8b1083f2` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_9d8094cf10583be96f7dfa952354305fc477b71816bac244ebbef7f18e575bfe` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `analyze_function` | FUN_00431d50 @ 0x431d50 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_9def03229c21a26129dd6f02021aa037efb0860b04c42eda2aba616788aa6bb3` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `analyze_function` | FUN_00446260 @ 0x446260 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_9fe7f56d27935b81e8811ee25b581a72ddcf5a4b71979155bbdfdc1b89fafbf7` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_a4611a27d40072913f2029dfbc2eb938fb5eedf21a156d38fb856e2ad4576043` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x434410 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_ad039d629e674b1b5a538f21b048367f8042e1d0ec668e27483d8c9dcddd12c3` | `runtime-data/evidence/septerra-rea-session-20261119-combat-pause.evidence.json` | `analyze_function` | FUN_00428c50 @ 0x428c50 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_a4838097c7a2f15f4071327470cea4274e0089c56ce49a0431bec0d72a44c20a` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_a63eae0a2b6f418b13a6af3d01c172b5327be04890baa77d4dff521258419b61` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_a9034e909c30a1566f273653f29cae28a72e99fef1bf7b60ee6f0e3a9b46b742` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `analyze_function` | FUN_004462c0 @ 0x4462c0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_b1c07d4815c70599a85b80efbefa1108045f55db4b68be5b00c730464ecc838b` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_b3e3ffc328303828aee76571ab3dd3b8e1309f9bb1dad5ecd8ed76a9c5b3f7f9` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00412b80 @ 0x412b80 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_bf45dbe31924da9e661df5772c21a3885aa45b7b113e6708bec4f991cd559f3d` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x43aad0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_c169e657147a89f1f4aa36da35c1e357fe65b2a24cbd1e91f16e8108bd8ec7f8` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_c2e1f2ac51917e2fb357f14e280d9ff3de1fe6e026075481e4d4748388b9cd79` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_c4394b4ce538c52630e1a5e62554b0d9e427958dafcb57a0e886d88185953009` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00445900 @ 0x445900 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_c7da8eb743c569e8b271c19a3c2c10b73f7f429200c47f72723cc1fdde3149d7` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0040e2a0 @ 0x40e2a0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_c8230109866ed42159ea6626258cff6d472a090861a97afbe5d37b38e469a2ee` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `analyze_function` | FUN_00412a00 @ 0x412a00 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_ca828e4cb5267ce5d026f89a58775ca44b7ed18743ef6044acf1c11b6d76e0f9` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_cd9c96e70e84bf3d8a2b4c5e8222213c4d5cc24c5abc910d35a6052f1b80cc49` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_d0c44f34346eedc818efa8b983caaf3da977d5e7469f5aa8773ebfdb3ed70338` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `analyze_function` | FUN_00431d50 @ 0x431d50 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_d3b93b4cf81eb43ebe41cc3ea00248a9e99e8a551441d5f6a443cb575bf7c195` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_00434410 @ 0x434410 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_dc6e32e1cb56de5cdb382bf453a2e7b38a907006fc2a885abf1321956be32e4f` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_dd011db7ece2f9a9a4a8f5f6c8c6d813aeac4a87819b17f51827bfb878ba7587` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_00432120 @ 0x432120 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_dd13dd2c20b61f4cc9cdf96d32660e5c78390eb1423f57e6e2a731bb8edebbe5` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_deffa11e11e70acee4e987e790dd0352c9a5d5ea18e74a0c9fc0a56dfaeaea47` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0043aad0 @ 0x43aad0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_df4cccd6f2063b8865ef2d6b28d61fd0c33c5b1034ff957162318c77ecf4b359` | `runtime-data/evidence/septerra-rea-session-20261106.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_df66e4df1e1468cb89c46200e175ae5b6638c5f31a7958459070f556f24df268` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_e16baa4edbe9084079f02f2ac8c6e7b2e1a38923b7b7fb427fcda372db178cdf` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_e703a49efb2b30d3f8266b61c5ade212296b79c41d4c9eb567d63e3b00f18175` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00445900 @ 0x445900 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_e7e9d0f705d6b2547575dc54ca9d17aa5762d4c9a5beb1441d3067c4080c7abc` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0040f5a0 @ 0x40f5a0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_ececa258c752e721d69a8dac8a591c1614c46d171e2cb919be4cdb3ed6b1a773` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_f0c1e67ae0004b0cade4274870ec3adc3f3e2a5fbe599cbadd1de81b866c2efd` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `procedure_pseudo_code` | 0x424a00 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_f2522db289d9a87fbb40e0e2b7abf25968a03c33e2de8d5dd308bfab6c690abc` | `runtime-data/evidence/septerra-rea-session-20261105-nextwork.evidence.json` | `analyze_function` | FUN_0040d1d0 @ 0x40d1d0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_f5601153c970ae4a01e19810e8eafef253cf2b0c4d0d9949aaf2b2fef0e4ba4f` | `runtime-data/evidence/septerra-rea-session-20261105.evidence.json` | `analyze_function` | FUN_00432600 @ 0x432600 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_0bbf13437c8031be5fd2a684575cb9a55575c53601b20331e9ee52f65f0b5d7c` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_pe_load_config` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2ae156511b29c08ee1ebd818bec66e3bb06eb0565c09175adfde54ee056dba20` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_07d88ed99b2b4cebb2b5241e06a2927039853acbd3c80e0775a1cb2d2d9b0c65` | `runtime-data/evidence/septerra-rea-session-20261106-index-observations.evidence.json` | `read_bytes` | — | observed | `136e9ac91f9bec52a50a50154fd3c90837f469ebe06ab2eae4233559580af1da` |
| `ev_07d8db301de3a6c190c3ab670ff911cc219014f59fb50d49484433109429f309` | `runtime-data/evidence/septerra-rea-session-20261106-text-record.evidence.json` | `read_bytes` | — | observed | `63e1fba38efa02513bd46df3ceca55a54d5c0847823b5e158150c23e0d8db53e` |
| `ev_6c25a32d192cbc1b13bd529dda56872442d0bc3c381b262396df85a5b223dd15` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_pe_resources` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_70c6006d2f3e12674c4f0400f4cf3e51c69ae912a78846755af8357d05d7267c` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_with_objdump` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_94a0d1bbf37f606e927f98a81a3a4dd5f108e9838fc9eb1f340d02219bcc1dca` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_with_objdump` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_981a7551ee4dfd5095564aa5d89c6d2f48bb73282cf31aa8bad7b5116a9c4c5b` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_with_objdump` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_b9eca297c9e6841bab5ac28f1018d150033632449d4f6a0c7da6d4163f5d8d5c` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_pe_imports` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_c3df7620b2957bc93b8b3862c009aa64243953fafb310cf0c35b6a4a5a8d4417` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_analysis_view` | — | derived | `2d876ef55babc5cdc0e75568c595f043f85eb7846379c032b100f8f96f8a7901` |
| `ev_ce53b7dc616487c2e066c544789a5b83b03c83b6bc2cfd460ea1443f67dc6b85` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_desktop_application` | — | observed | `2d876ef55babc5cdc0e75568c595f043f85eb7846379c032b100f8f96f8a7901` |
| `ev_d52791a517cf1f43e9c14d16de9877190356a3d5c3248f5aa0f7950f7e66cf9b` | `runtime-data/evidence/septerra-rea-session-20261106-index-observations.evidence.json` | `read_bytes` | — | observed | `136e9ac91f9bec52a50a50154fd3c90837f469ebe06ab2eae4233559580af1da` |
| `ev_e66e9c1a057c3f98aa7f01fd47bb35715b5e09c7b3107596fd19ad742acf72fc` | `runtime-data/evidence/septerra-rea-session-20261106-index-observations.evidence.json` | `read_bytes` | — | observed | `136e9ac91f9bec52a50a50154fd3c90837f469ebe06ab2eae4233559580af1da` |
| `ev_e99af62bd9ae8e0c0de26042a2795135fb5092cf16406b56585cfba8b9908ad2` | `runtime-data/evidence/septerra-rea-session-20261106-rederived.evidence.json` | `inspect_managed_artifact` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2fb3f39be3ad3e2b0c10cca314c5c6827b35a8a89ad104b689047a1c118cac46` | `runtime-data/evidence/septerra-rea-session-20261105-save-path.evidence.json` | `procedure_pseudo_code` | `0x446040` | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |

| `ev_87ad2ccd88e334228de4ae1a94432ebfa1acb783b6c3f91a1a7d89be1631b045` | `runtime-data/evidence/septerra-rea-session-20261105-save-path.evidence.json` | `procedure_pseudo_code` | `0x445460` | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_beb10e24bc77ccd07f46dcb3fefdabb2fb9726cc6bf00c5e29037a2628df222e` | `runtime-data/evidence/septerra-rea-session-20261105-save-path.evidence.json` | `procedure_pseudo_code` | `0x432870` | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_e4c091ed28d7822228dd65eff35a21b946cac37a93c8fbd56291b99c17c03de1` | `runtime-data/evidence/septerra-rea-session-20261105-save-path.evidence.json` | `procedure_pseudo_code` | `0x431e20` | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_f59013e68e0f939463ac63644c88e8142de8bdf94a3c872335ac6c72974701cc` | `runtime-data/evidence/septerra-rea-session-20261105-save-path.evidence.json` | `analyze_function` | `FUN_00445460 @ 0x445460` | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |

## Supplemental Evidence ID index: combat and controls (2026-11-06)

The 59 records below are exported as one durable bundle.

| Evidence ID | Bundle | Operation | Procedure / query | Confidence | Target SHA-256 |
|---|---|---|---|---|---|
| `ev_02c29b8bc4e5e12c1d01f7ac3991dd63e405611ab07700cd597ef3e2b6093d3e` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `find_xrefs_to_name` | WndProc | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_0372bfae5d13ead0525a74f4d9bf4cd46f2854f8e44f9bd3797c37477842e2a1` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x442bf0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_085ceac0c6770f12cdb87c762fb82ebd63f1a3c23bfdcfc93188b9683539c7f1` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `resolve_containing_procedure` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_0c1c18c8f828ce89a0820dc48006e53ad125c9d53262f94cd49585d75912d963` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `search_strings` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_0c3f5cb40f28dd180a33bd114ccb10fdc82ebbd1908d7e5eb8773a14f1541c24` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `find_xrefs_to_name` | GetAsyncKeyState | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_112577d4f9567e94bcfcf7b3edc61b3726e5d0749a5d297d420616e6c4c0c61a` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | USER32.DLL::GetAsyncKeyState | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2410b8c53139ddc506902ffe728090a992dcd3c804a16dc32868946fa3cca712` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x464bb0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_256e0245b5757025b711f0a9e96fa78302a1ff66ea839be0db94b679782d70c2` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x4156a0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_28fd67b51eee351b1baa80c739c18f7f88687c112335b1597419e720c645923e` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x416500 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2b680e3a6e8302b4e54d5184694dd4b392cb7bc7df21145eb3e852320544f852` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_2fa7dffe6cdc5e28a889f7865e8178297fd62d6cb38b7f850356836fb97e68bb` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | 0x40be30 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_30cece76c628d85eaa0413dc591a8a4dbb026fedeffec14650432ab11de70a05` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `search_procedures` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_32b3aee61d8386d4a36a1e582b14e900153a2e349a3fd81627b08a4cb8b65365` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | 0x4156a0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_3407669e18fd0b816d6ecc104cdac599d3ddfec8f2de08e0c92571b43f3d87fd` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | USER32.DLL::RegisterClassA | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_3736e611618cd0051494bf1c1735fe76e033363fa69d6618b716c6caa05e1c74` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x4649f0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_40064dfd688eadb6700f5c9beff5910141fdc412098cc86e0ca7e46160f7c0bf` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `find_xrefs_to_name` | FUN_00442bf0 | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_59a91b8590ceebcab22d05088fd4b5630432a9c943c63e47ace3eb74ea519c0a` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `find_xrefs_to_name` | Sleep | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_6528ec7b2ce252b5dd652c01559a99eea2675a50563d7d522beb15f4680b01f1` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_68e87685e37b55c040d034b3d3acd549b2c47ef8d0b048f338569c35c260a410` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_695c7c815f4b360cfaed8cffb3f3aa8695beaf21857dd53a4c36a06798a8543d` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | FUN_0043b180 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_6ab6035b1df59f930f3055633ecfe2083af0980e3d3aa23e608c46048c093427` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | USER32.DLL::DefWindowProcA | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_6eb8705c8b62d561d780d85002ac6e4f796252b580be804eb7ea13d1c6504cd4` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `resolve_containing_procedure` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_737e04107f8645ae3cda40819f649ea89ff5a693dbf04344f0dc441faecabc98` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x4046e0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_74cc5f2beb0b7e2a51a2350260fc4dac0a4710b16ccfcbf655c963faebf2d16f` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | 0x40b200 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_78cf4a133fb77d6b87d5fdfcace2377796d66d02fa80eba09e89f952c92a1066` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x40a8d0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_8016cc4b7ebcf5f64b25bd6d0741fa2eac14b8abe1c9a55e243bde18624ae5a6` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | USER32.DLL::GetMessageA | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_85f9da9eb9619f85bcbf9eb451373d9be88bffb0d8d692dbf72fbc6fad1c0365` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x40b200 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_8715c7a0b6d545b13b33c32abafcf9c71a70118ad817d00078795155022b772c` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | 0x4046e0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_8745ff4fe54d1cec42500b02a13f2619e75c09c7ffaa6e3d067539338227e315` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x40ca30 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_89135751d54f859a6e8313a3021cab5908093c3ca80378ab2577273824f6b3f7` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | KERNEL32.DLL::Sleep | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_893ae29fc080bc0a98f15c8576635a0d9d2095ebbaa58c0069afb0a059933739` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x40be30 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_8c68100d0f8fa2f778d2f916cc025f4d6948ad124f96c2dced884b2be6d5c218` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | 0x412b80 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_909bdf0ff8ba31dfe0f61fb62ced5b2ab3ff267bd7c68b198b6d74bd4a2d2099` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | FUN_004156a0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_9449643b306c924661ea3c3a94c10a96666cb535eee68803e703040f9cf5690d` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x464460 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_94dfe2a89910849f6ac1b2df24bee6f220bde72b0e88666da1b41c892ce3c818` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `xrefs` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_957ac487dd4835b6a8f8f23fabf4675ed9f533cf00ca33483a69914aee625391` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `resolve_containing_procedure` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_96caa8ef9211706cdb5698d992899aa7568161dc89343c83bb912bda30b1fb64` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_a20b387d52a183be93a1e415bd1b4b6e57892310da96772f71b5689114560b4e` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `resolve_containing_procedure` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_a2558cc1c8bfcdc54a06078afbf108f2b9972e69606fc97f00e8a6ddb1565674` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | FUN_00431eb0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_a38cb07d8e1fc26a567920643979c359632b6fde9964f8101ea552d278da0134` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x4651c0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_a485b8c42a262ab1d0e5db39bc887a456e9b30a1d4225f58591f09cb4f30c7d0` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x40b1c0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_ae50091b1272cfaf0c35b8b1b32cebfd3a67a75d9cc62d8eaa831dc15e3696ad` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x43b180 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_b4700dddbadcdee77e25881e6ad3cf9a8692dc9105bedf046e8d903cbd7c1703` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_b9135324f74a97d11dfd019addc2a422c94ab381e257b326fbc093232f651ac9` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | USER32.DLL::DispatchMessageA | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_c554ebad68aae7cc423e5445f6385ea6252b66ae4e264c8456fb256ea9249759` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x40c670 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_c5f2c69214394413a47c82ed8d1b7a71d6f1df1684f1aa928f8c5778875f45ee` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x411730 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_c9701d9105c5fbf7bd6eb605ed9826ae3679d4fdae3e57602219cfd597cb2d95` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | FUN_00442bf0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_d1856742d6217454bc7d21b64c9840c8ab0d93d51fdf8eda333cb36c1c852538` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_pseudo_code` | 0x464ac0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_d3e6271c1f7356815f3142769f095300c9f6f2def67fa8dd186381032682f98d` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | FUN_0040be30 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_d4f01ccc62b41cf2827c6cf683b1c6920d596835ef5de52439653dc3fff024de` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `search_strings` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_dc126724919dbec331f93f2f014e1ca6c7d6434b12088dcbead396aa812869c0` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_dc8665bf2e616bdfb0791010440d3dc6bb5ea6d05fb09a599b602ad14adf862b` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `inspect_analysis_view` | — | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_e0f2a63aa5ab7a6746209fea8a55b24270687e4d83546773ec43bdacdce11915` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `resolve_containing_procedure` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_e5366a68205f5ccc4e09a69ac53d21e01c8722126d9602be6427bd53cb4631ab` | `runtime-data/evidence/septerra-rea-session-20261119-combat-pause.evidence.json` | `inspect_analysis_view` | 0x439b40 summary | derived | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_e72463cbc07f84868e16abf2359c0137a151247686685907a3509c877c373e4d` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | 0x40be30 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_e921a12835ed4d4fa13a84bf4cbc09c822a2252cb7b3a2689e4b119dd7d8140b` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | FUN_00428240 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_eb48ac1bca58587fad5f71a18d27cc06017855e4aed640c0e0d8cc9fd233d479` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `search_procedures` | — | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_ee46f6c80961aa7b415c214d75dc9957b47235b96560f920fae9a9081cc64700` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | FUN_00428240 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_f6f2a9e085da869ebf967949135ee6284c3dab5b599bb4ab062c84379f7fc875` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `procedure_callers` | FUN_0040b200 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_febfcf1446a511b3db79f758cee6a610d92df687481031adc92bc767e55aaf18` | `runtime-data/evidence/septerra-rea-session-20261106-combat-controls.evidence.json` | `analyze_function` | 0x431ed0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_ab17eb75ac5d23f9e52b24d90fb9c6b4bb7badf9bcd99af3bc5b6b0cbb21bc62` | `runtime-data/evidence/septerra-rea-session-20261106-controls-design.evidence.json` | `read_bytes` | 0x4a43f8 (12 bytes) | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_b9fcb9783ddb38c1538d1c66ad305292cc8be63ce17ec2e46bb881cb77ca796e` | `runtime-data/evidence/septerra-rea-session-20261106-controls-design.evidence.json` | `procedure_assembly` | 0x40a8d0 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_fef48aa94d85e0cd45b13b3f7a274a2694d907307bfda8405896f538e4a9ebca` | `runtime-data/evidence/septerra-rea-session-20261106-controls-design.evidence.json` | `procedure_assembly` | 0x411730 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_d0da0bc870c8af66a62521c7e7686aad670a2914afcf4f8cd1be2945dfd30885` | `runtime-data/evidence/septerra-rea-session-20261106-combat-pause-followup.evidence.json` | `procedure_pseudo_code` | 0x428c50 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |
| `ev_1c2ca7af2f383bc7712c4ca5ea90f89164f736735cd7e629677c6f263d98c793` | `runtime-data/evidence/septerra-rea-session-20261106-combat-pause-followup.evidence.json` | `procedure_assembly` | 0x428c50 | observed | `dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a` |

## Previously unresolved citations

All eight earlier citations now resolve to durable REA records or have been replaced. Six exact IDs were recovered in the new executable bundle. The old managed-inspection ID resolves to a summary projection; findings now cite the full primary record `ev_e99af62bd9ae8e0c0de26042a2795135fb5092cf16406b56585cfba8b9908ad2`. The old desktop-inventory ID remains unavailable and is replaced by primary record `ev_ce53b7dc616487c2e066c544789a5b83b03c83b6bc2cfd460ea1443f67dc6b85`. No unresolved citation remains in current findings.

| Earlier citation | Current disposition |
|---|---|
| `ev_0bbf13437c8031be5fd2a684575cb9a55575c53601b20331e9ee52f65f0b5d7c` | Exact ID recovered; `inspect_pe_load_config`. |
| `ev_2ae156511b29c08ee1ebd818bec66e3bb06eb0565c09175adfde54ee056dba20` | Durable summary projection recovered; primary dossier is `ev_e99af62bd9ae8e0c0de26042a2795135fb5092cf16406b56585cfba8b9908ad2`. |
| `ev_6c25a32d192cbc1b13bd529dda56872442d0bc3c381b262396df85a5b223dd15` | Exact ID recovered; `inspect_pe_resources`. |
| `ev_70c6006d2f3e12674c4f0400f4cf3e51c69ae912a78846755af8357d05d7267c` | Exact ID recovered; GNU objdump symbols. |
| `ev_94a0d1bbf37f606e927f98a81a3a4dd5f108e9838fc9eb1f340d02219bcc1dca` | Exact ID recovered; GNU objdump section headers. |
| `ev_981a7551ee4dfd5095564aa5d89c6d2f48bb73282cf31aa8bad7b5116a9c4c5b` | Exact ID recovered; GNU objdump file headers. |
| `ev_b9eca297c9e6841bab5ac28f1018d150033632449d4f6a0c7da6d4163f5d8d5c` | Exact ID recovered; `inspect_pe_imports`. |
| `ev_dc02ad9f1e769852282a646342b6f68c7935c8bf36cbd240617c76bd8055b908` | Replaced by primary desktop inventory record `ev_ce53b7dc616487c2e066c544789a5b83b03c83b6bc2cfd460ea1443f67dc6b85`. |

## Supplemental Evidence ID index: combat action trace (2026-11-06)

The 29 records below are exported in
`runtime-data/evidence/septerra-rea-session-20261106-combat-action.evidence.json`
for target SHA-256
`dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`. Bundle
SHA-256 is
`8e6a166488097a040c6ae98140290147cf24877ca0cca77e03495e5cfa70cf1a`.

| Evidence ID | Operation | Procedure / query | Confidence |
|---|---|---|---|
| `ev_03045030601c372cfc9f5917a2412549177e203cb25e60c2bff8b3f0e30ac458` | `procedure_callers` | `0x42fa60` | observed |
| `ev_03d2291583b8d4057e8c46e527aae260b041a67adae1499307e735c7b4f19706` | `analyze_function` | `0x42ad30` | observed |
| `ev_1013a6a34b9bf7de8d4f55212501a7d9600ab4f3c127ec25d42e04400265dd6d` | `procedure_callees` | `0x43b180` | observed |
| `ev_24cd38c93ded9ca3b15d06215a5720513c0864898f794abf05b777d82f212b7e` | `procedure_callees` | `0x43c500` | observed |
| `ev_3d9f4b2e75a465e3becaeb4c36bc9d844c88b672f95edb762f19893e42e04c0a` | `analyze_function` | `0x42a310` | observed |
| `ev_57c518f154c988e66a02c644510ebf27f80d8b28ba91a8d20f2418df48415a45` | `analyze_function` | `0x42fa60` | observed |
| `ev_5ae815e583b0e943c1b574b2509a50ebed5478d5ebeca5c55296fb25a088e635` | `procedure_callees` | `0x43a2c0` | observed |
| `ev_5e54f55c455f13fc8ea2b9e84709fc3c6f41584cb5da119c3c6adab0f51974c7` | `procedure_pseudo_code` | `0x42b0f0` | observed |
| `ev_63d955240b9a38ceda3b8048ef5a94e7c21e787f7c16d8006dc8d4bab8399e62` | `procedure_pseudo_code` | `0x42ad30` | observed |
| `ev_6aeabd79afcd3011a37d01bf1d58f78d3916d0fce5181f117d51927f6a10ccc4` | `procedure_callees` | `0x42eb30` | observed |
| `ev_8f38c54ca45e3a2a9daa26e5b676fba9b81c621d4cf30fdc807d6b412e076010` | `inspect_analysis_view` | `0x42eb30` | derived |
| `ev_96e502ad3e486ae2f2b4cf6a19f968a173b848b85cbb1baf35cc7c25b79ae869` | `procedure_callers` | `0x42eb30` | observed |
| `ev_9ec9f6b205376620c0861598459294c46f4ade72a819e0bb33e81a9908e9a113` | `procedure_callees` | `0x42ee90` | observed |
| `ev_a46b4e200b277fb9286da14c4fdcc66ef7646c283b604779e5c0c99ede04fbcb` | `procedure_pseudo_code` | `0x42ee90` | observed |
| `ev_ae50091b1272cfaf0c35b8b1b32cebfd3a67a75d9cc62d8eaa831dc15e3696ad` | `procedure_pseudo_code` | `0x43b180` | observed |
| `ev_b715e89b74c20b858f5fa326613935e9951d043a0cf2d454206fd16616c0dee1` | `procedure_pseudo_code` | `0x43a2c0` | observed |
| `ev_b97d1aad19165bc81a4dfa09330bf403d9c067c4080f8015a0de008e3c163a9e` | `inspect_analysis_view` | `0x42a310` | derived |
| `ev_bf4deb311819587e2e34957620e4caffaad3c20a5945199c7e8b873b7fafb3ea` | `inspect_analysis_view` | `0x42fa60` | derived |
| `ev_c18a0b9f21e22434c3a3312aa56dbc44a5e6c9968f634dff0ae74e0a01c2da03` | `analyze_function` | `0x43b180` | observed |
| `ev_cbfda7654d8cf43d2433be690e87d25cad55e56d78bdaafd507547bba1a73215` | `procedure_pseudo_code` | `0x43c500` | observed |
| `ev_cc049c97f5cc8840494d0248323886b254fce496a70f21cf17a9da55b7472bc0` | `procedure_pseudo_code` | `0x42fa60` | observed |
| `ev_d21a1282df1e491dc8e48d5c7669df183c9fb4073714dbd911538711c37fd6ce` | `inspect_analysis_view` | `0x42ee90` | derived |
| `ev_d224121777ae914da0ff05cf978367844099eba30afe1f95691783e15bc62e10` | `procedure_pseudo_code` | `0x42eb30` | observed |

*** End of File

| `ev_ddabe2c93daf5de798046a0e8dd940d2fc822ce5c6c544e74267dc9d981dc01c` | `procedure_callers` | `0x42b0f0` | observed |
| `ev_eb7bc8a3c5fb637aa3158678fb394dda9edb453cbb0252bf5465697baeb8ee0c` | `procedure_pseudo_code` | `0x42a310` | observed |
| `ev_f036872a5a08fa58bbcf58f1a0522b5d4f21f2a0e53988615a62c97ad445f905` | `analyze_function` | `0x42ee90` | observed |
| `ev_f18631c157fc0dcf6f64fe471d8bcbfa7161bd6b1a73c844e183da1e795f3864` | `inspect_analysis_view` | `0x42ad30` | derived |
| `ev_f3b03b395d479b333aac5409938b4de91c298462873ce0974bec52bb0371b2a7` | `analyze_function` | `0x42eb30` | observed |
| `ev_fff461a30967aa715108151ab51b8908cfca8fc195a31eb5dd41aecafdb7d540` | `procedure_callers` | `0x43b180` | observed |

## Supplemental Evidence ID index: modern-controls design (2026-11-06)

The four records are exported in
`runtime-data/evidence/septerra-rea-session-20261106-controls-design.evidence.json`
for target SHA-256
`dac9c8a2038f8bfdfd23367b4fc8544bacd6a485a092d5019bdda5d535c5446a`.
Bundle SHA-256 is
`99b8cc48b817b408a9ff5f5a52d32b0bbe6b83ce50e042c95063c58993f94a22`.
Three IDs are new; the loader pseudocode ID is re-exported from the previous
controls trace.

| Evidence ID | Operation | Procedure / query | Confidence |
|---|---|---|---|
| `ev_0372bfae5d13ead0525a74f4d9bf4cd46f2854f8e44f9bd3797c37477842e2a1` | `procedure_pseudo_code` | `0x442bf0` | observed |
| `ev_ab17eb75ac5d23f9e52b24d90fb9c6b4bb7badf9bcd99af3bc5b6b0cbb21bc62` | `read_bytes` | `0x4a43f8`, 12 initialized bytes | observed |
| `ev_b9fcb9783ddb38c1538d1c66ad305292cc8be63ce17ec2e46bb881cb77ca796e` | `procedure_assembly` | `0x40a8d0` dispatcher | observed |
| `ev_fef48aa94d85e0cd45b13b3f7a274a2694d907307bfda8405896f538e4a9ebca` | `procedure_assembly` | `0x411730` window procedure | observed |

## Supplemental Evidence ID index: combat-pause follow-up (2026-11-06)

The six records are exported in
`runtime-data/evidence/septerra-rea-session-20261106-combat-pause-followup.evidence.json`
for the same executable digest. Bundle SHA-256 is
`421cf4a999ee6ad9f848f14fd81e6e0b2f3aab303c32df7b6e8123a50b23729a`.
Two IDs are new; the action/state path records are re-exported for a durable
single-bundle checkpoint.

| Evidence ID | Operation | Procedure / query | Confidence |
|---|---|---|---|
| `ev_1c2ca7af2f383bc7712c4ca5ea90f89164f736735cd7e629677c6f263d98c793` | `procedure_assembly` | `0x428c50` event scheduling | observed |
| `ev_63d955240b9a38ceda3b8048ef5a94e7c21e787f7c16d8006dc8d4bab8399e62` | `procedure_pseudo_code` | `0x42ad30` | observed |
| `ev_a46b4e200b277fb9286da14c4fdcc66ef7646c283b604779e5c0c99ede04fbcb` | `procedure_pseudo_code` | `0x42ee90` | observed |
| `ev_cc049c97f5cc8840494d0248323886b254fce496a70f21cf17a9da55b7472bc0` | `procedure_pseudo_code` | `0x42fa60` | observed |
| `ev_d0da0bc870c8af66a62521c7e7686aad670a2914afcf4f8cd1be2945dfd30885` | `procedure_pseudo_code` | `0x428c50` | observed |
| `ev_d224121777ae914da0ff05cf978367844099eba30afe1f95691783e15bc62e10` | `procedure_pseudo_code` | `0x42eb30` | observed |

## Supplemental Evidence ID index: HotKeys fallback re-check (2026-12-03)

The one-record bundle is exported at
`runtime-data/evidence/septerra-rea-session-20261203-hotkeys-recheck.evidence.json`
for the same executable digest. Bundle SHA-256 is
`02a5c2cd1cef8f73f446639d8a4522b1af8929a06069894daceb6de248905bb5`.

| Evidence ID | Operation | Procedure / query | Confidence |
|---|---|---|---|
| `ev_f9746ff0947c30b579f220526246d76e2d78932dc98a16c0f32f0cc1873ef7f2` | `procedure_pseudo_code` | `0x442bf0` HotKeys INI loader | observed |
