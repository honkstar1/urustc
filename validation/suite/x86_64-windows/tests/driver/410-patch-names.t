// For patching (/hotpatch) every section has a symbol and static constants
// have theirs, and each variable its own initializer; ordinary objects stay without them.
// Literals and constants have Clang's names in both, so that the linker keeps one of each.
{"steps": [
  {"urc": ["--driver-mode=cl", "/c", "source.cpp", "/Foplain.obj"]},
  {"lacks": ["plain.obj", "$pdata$", "$unwind$", "the_static_table", "??__E", "$initializer$", "??_C@", "__real@"]},
  {"urc": ["--driver-mode=cl", "/c", "/hotpatch", "source.cpp", "/Fopatch.obj"]},
  {"holds": ["patch.obj", "$pdata$", "$unwind$", "the_static_table", "the_static_counter",
             "??__Ethe_first_object@@YAXXZ", "??__Ethe_started_value@@YAXXZ", "??__Ethe_inline_object@@YAXXZ",
             "?the_started_value@@3HA$initializer$",
             "??_C@_0P@BJCIDDJE@hello?0?5literal?$AA@", "??_C@_1M@GINHBNC@?$AAh?$AAe?$AAl?$AAl?$AAo?$AA?$AA@",
             "__real@400c000000000000", "__real@3fa00000"]}
]}
