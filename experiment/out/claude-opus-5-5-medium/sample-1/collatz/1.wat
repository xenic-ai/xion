(module
  (memory (export "memory") 16)
  ;; The answer is the largest "record" start <= N, where a record is a number
  ;; whose chain is strictly longer than that of every smaller number.
  ;; Each power-of-two range holds at most 4 records.
  ;; Bytes 0..19: for k = floor(log2 N), address of the first record in [2^k, 2^(k+1)), minus 4.
  (data (i32.const 0)
    "\1c\20\28\30\34\40\44\4c\58\60\6c\70\80\84\8c\98\a4\ac\bc\c4")
  ;; Records as little-endian i32, followed by two large sentinels.
  (data (i32.const 32)
    "\01\00\00\00\02\00\00\00\03\00\00\00\06\00\00\00"
    "\07\00\00\00\09\00\00\00\12\00\00\00\19\00\00\00"
    "\1b\00\00\00\36\00\00\00\49\00\00\00\61\00\00\00"
    "\81\00\00\00\ab\00\00\00\e7\00\00\00\39\01\00\00"
    "\47\01\00\00\89\02\00\00\bf\02\00\00\67\03\00\00"
    "\89\04\00\00\af\08\00\00\9f\09\00\00\67\0b\00\00"
    "\7f\0e\00\00\1b\18\00\00\db\2a\00\00\c7\33\00\00"
    "\ef\44\00\00\e9\5b\00\00\ff\67\00\00\bf\85\00\00"
    "\47\8b\00\00\2f\cd\00\00\e7\2c\01\00\ff\9e\01\00"
    "\fb\2c\02\00\ff\61\02\00\2f\4d\03\00\e7\84\03\00"
    "\9b\41\06\00\bf\cf\07\00\9b\8e\09\00\a7\c8\0c\00"
    "\ff\ff\ff\7f\ff\ff\ff\7f")
  (func (export "collatz") (param $n i64) (result i64)
    (local $m i32) (local $p i32)
    (local.set $m (i32.wrap_i64 (local.get $n)))
    (local.set $p
      (i32.load8_u
        (i32.sub (i32.const 31) (i32.clz (local.get $m)))))
    (i64.load32_u
      (i32.add
        (local.get $p)
        (i32.shl
          (i32.popcnt
            (i32x4.bitmask
              (i32x4.le_s
                (v128.load offset=4 align=4 (local.get $p))
                (i32x4.splat (local.get $m)))))
          (i32.const 2)))))
)