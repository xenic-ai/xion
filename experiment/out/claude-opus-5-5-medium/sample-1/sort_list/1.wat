(module
  (memory (export "memory") 16)
  ;; 0..8191 and 8192..16383: histograms; 16384..: scratch buffer
  (global $buf (mut i32) (i32.const 16384))
  (global $cap (mut i32) (i32.const 1032192))

  ;; returns scratch pointer with at least $need bytes, or 0 on failure
  (func $scratch (param $need i32) (result i32)
    (local $want i32) (local $base i32) (local $pages i32) (local $old i32)
    (if (i32.le_u (local.get $need) (global.get $cap))
      (then (return (global.get $buf))))
    (local.set $want (i32.shl (global.get $cap) (i32.const 1)))
    (if (i32.lt_u (local.get $want) (local.get $need))
      (then (local.set $want (local.get $need))))
    (if (i32.eq (i32.shl (memory.size) (i32.const 16))
                (i32.add (global.get $buf) (global.get $cap)))
      (then (local.set $base (global.get $cap))))
    (local.set $pages (i32.add (i32.shr_u (i32.sub (local.get $want) (local.get $base)) (i32.const 16)) (i32.const 1)))
    (local.set $old (memory.grow (local.get $pages)))
    (if (i32.eq (local.get $old) (i32.const -1))
      (then
        (local.set $pages (i32.add (i32.shr_u (i32.sub (local.get $need) (local.get $base)) (i32.const 16)) (i32.const 1)))
        (local.set $old (memory.grow (local.get $pages)))
        (if (i32.eq (local.get $old) (i32.const -1))
          (then (return (i32.const 0))))))
    (if (i32.eqz (local.get $base))
      (then (global.set $buf (i32.shl (local.get $old) (i32.const 16)))))
    (global.set $cap (i32.add (local.get $base) (i32.shl (local.get $pages) (i32.const 16))))
    (global.get $buf))

  ;; insertion sort
  (func $ins (param $a i32) (param $n i32)
    (local $end i32) (local $p i32) (local $q i32) (local $x i64) (local $y i64)
    (if (i32.lt_u (local.get $n) (i32.const 2)) (then (return)))
    (local.set $end (i32.add (local.get $a) (i32.shl (local.get $n) (i32.const 3))))
    (local.set $p (i32.add (local.get $a) (i32.const 8)))
    (loop $outer
      (local.set $x (i64.load (local.get $p)))
      (local.set $q (local.get $p))
      (block $done
        (loop $inner
          (local.set $y (i64.load (i32.sub (local.get $q) (i32.const 8))))
          (br_if $done (i64.le_s (local.get $y) (local.get $x)))
          (i64.store (local.get $q) (local.get $y))
          (local.set $q (i32.sub (local.get $q) (i32.const 8)))
          (br_if $inner (i32.ne (local.get $q) (local.get $a)))))
      (i64.store (local.get $q) (local.get $x))
      (local.set $p (i32.add (local.get $p) (i32.const 8)))
      (br_if $outer (i32.ne (local.get $p) (local.get $end)))))

  ;; merge sort of a[0..n); result goes to a (flag=0) or t (flag=1)
  (func $ms (param $a i32) (param $t i32) (param $n i32) (param $flag i32)
    (local $h i32) (local $hb i32) (local $src i32) (local $out i32) (local $oe i32)
    (local $lp i32) (local $rp i32) (local $le i32) (local $re i32)
    (local $c i32) (local $x i64) (local $y i64)
    (if (i32.le_u (local.get $n) (i32.const 16))
      (then
        (call $ins (local.get $a) (local.get $n))
        (if (local.get $flag)
          (then (memory.copy (local.get $t) (local.get $a) (i32.shl (local.get $n) (i32.const 3)))))
        (return)))
    (local.set $h (i32.shr_u (local.get $n) (i32.const 1)))
    (local.set $hb (i32.shl (local.get $h) (i32.const 3)))
    (call $ms (local.get $a) (local.get $t) (local.get $h) (i32.xor (local.get $flag) (i32.const 1)))
    (call $ms (i32.add (local.get $a) (local.get $hb)) (i32.add (local.get $t) (local.get $hb))
              (i32.sub (local.get $n) (local.get $h)) (i32.xor (local.get $flag) (i32.const 1)))
    (local.set $src (select (local.get $a) (local.get $t) (local.get $flag)))
    (local.set $out (select (local.get $t) (local.get $a) (local.get $flag)))
    (local.set $lp (local.get $src))
    (local.set $rp (i32.add (local.get $src) (local.get $hb)))
    (local.set $le (i32.sub (local.get $rp) (i32.const 8)))
    (local.set $c (i32.sub (i32.shl (local.get $n) (i32.const 3)) (i32.const 8)))
    (local.set $re (i32.add (local.get $src) (local.get $c)))
    (local.set $oe (i32.add (local.get $out) (local.get $c)))
    (loop $m
      ;; front: emit the smaller
      (local.set $x (i64.load (local.get $lp)))
      (local.set $y (i64.load (local.get $rp)))
      (local.set $c (i64.lt_s (local.get $y) (local.get $x)))
      (i64.store (local.get $out) (select (local.get $y) (local.get $x) (local.get $c)))
      (local.set $c (i32.shl (local.get $c) (i32.const 3)))
      (local.set $rp (i32.add (local.get $rp) (local.get $c)))
      (local.set $lp (i32.sub (i32.add (local.get $lp) (i32.const 8)) (local.get $c)))
      (local.set $out (i32.add (local.get $out) (i32.const 8)))
      ;; back: emit the larger
      (local.set $x (i64.load (local.get $le)))
      (local.set $y (i64.load (local.get $re)))
      (local.set $c (i64.lt_s (local.get $y) (local.get $x)))
      (i64.store (local.get $oe) (select (local.get $x) (local.get $y) (local.get $c)))
      (local.set $c (i32.shl (local.get $c) (i32.const 3)))
      (local.set $le (i32.sub (local.get $le) (local.get $c)))
      (local.set $re (i32.add (i32.sub (local.get $re) (i32.const 8)) (local.get $c)))
      (local.set $oe (i32.sub (local.get $oe) (i32.const 8)))
      (br_if $m (local.tee $h (i32.sub (local.get $h) (i32.const 1)))))
    (if (i32.and (local.get $n) (i32.const 1))
      (then
        (i64.store (local.get $out)
          (i64.load (select (local.get $lp) (local.get $rp)
            (i32.le_u (local.get $lp) (local.get $le))))))))

  ;; heapsort, used only when no scratch memory can be obtained
  (func $sift (param $a i32) (param $i i32) (param $n i32)
    (local $v i64) (local $c i32) (local $p i32) (local $x i64)
    (local.set $v (i64.load (i32.add (local.get $a) (i32.shl (local.get $i) (i32.const 3)))))
    (block $done
      (loop $l
        (local.set $c (i32.add (i32.shl (local.get $i) (i32.const 1)) (i32.const 1)))
        (br_if $done (i32.ge_u (local.get $c) (local.get $n)))
        (local.set $p (i32.add (local.get $a) (i32.shl (local.get $c) (i32.const 3))))
        (if (i32.lt_u (i32.add (local.get $c) (i32.const 1)) (local.get $n))
          (then
            (if (i64.gt_s (i64.load offset=8 (local.get $p)) (i64.load (local.get $p)))
              (then
                (local.set $c (i32.add (local.get $c) (i32.const 1)))
                (local.set $p (i32.add (local.get $p) (i32.const 8)))))))
        (local.set $x (i64.load (local.get $p)))
        (br_if $done (i64.le_s (local.get $x) (local.get $v)))
        (i64.store (i32.add (local.get $a) (i32.shl (local.get $i) (i32.const 3))) (local.get $x))
        (local.set $i (local.get $c))
        (br $l)))
    (i64.store (i32.add (local.get $a) (i32.shl (local.get $i) (i32.const 3))) (local.get $v)))

  (func $heap (param $a i32) (param $n i32)
    (local $i i32) (local $p i32) (local $x i64)
    (local.set $i (i32.shr_u (local.get $n) (i32.const 1)))
    (loop $b
      (local.set $i (i32.sub (local.get $i) (i32.const 1)))
      (call $sift (local.get $a) (local.get $i) (local.get $n))
      (br_if $b (local.get $i)))
    (local.set $i (i32.sub (local.get $n) (i32.const 1)))
    (loop $s
      (local.set $p (i32.add (local.get $a) (i32.shl (local.get $i) (i32.const 3))))
      (local.set $x (i64.load (local.get $p)))
      (i64.store (local.get $p) (i64.load (local.get $a)))
      (i64.store (local.get $a) (local.get $x))
      (call $sift (local.get $a) (i32.const 0) (local.get $i))
      (br_if $s (local.tee $i (i32.sub (local.get $i) (i32.const 1))))))

  (func (export "sort_list") (param $a i32) (param $n i32) (result i64)
    (local $end i32) (local $p i32) (local $q i32) (local $x i64) (local $y i64)
    (local $vx v128) (local $mn v128) (local $mx v128) (local $m v128)
    (local $min i64) (local $max i64) (local $bits i32) (local $passes i32)
    (local $w i32) (local $mask i32) (local $tbl i32)
    (local $src i32) (local $dst i32) (local $h1 i32) (local $h2 i32)
    (local $s1 i64) (local $s2 i64) (local $c i32) (local $d i32) (local $k i64)
    (if (i32.le_s (local.get $n) (i32.const 16))
      (then
        (if (i32.gt_s (local.get $n) (i32.const 1))
          (then (call $ins (local.get $a) (local.get $n))))
        (return (i64.const 0))))
    (local.set $end (i32.add (local.get $a) (i32.shl (local.get $n) (i32.const 3))))

    ;; already ascending?
    (local.set $p (local.get $a))
    (local.set $y (i64.load (local.get $a)))
    (block $notasc
      (loop $l
        (local.set $p (i32.add (local.get $p) (i32.const 8)))
        (if (i32.eq (local.get $p) (local.get $end)) (then (return (i64.const 0))))
        (local.set $x (i64.load (local.get $p)))
        (br_if $notasc (i64.lt_s (local.get $x) (local.get $y)))
        (local.set $y (local.get $x))
        (br $l)))

    ;; descending?
    (if (i32.eq (local.get $p) (i32.add (local.get $a) (i32.const 8)))
      (then
        (block $notdesc
          (loop $l
            (local.set $y (local.get $x))
            (local.set $p (i32.add (local.get $p) (i32.const 8)))
            (if (i32.ne (local.get $p) (local.get $end))
              (then
                (local.set $x (i64.load (local.get $p)))
                (br_if $notdesc (i64.gt_s (local.get $x) (local.get $y)))
                (br $l))))
          ;; reverse in place
          (local.set $p (local.get $a))
          (local.set $q (i32.sub (local.get $end) (i32.const 8)))
          (loop $r
            (local.set $x (i64.load (local.get $p)))
            (i64.store (local.get $p) (i64.load (local.get $q)))
            (i64.store (local.get $q) (local.get $x))
            (local.set $p (i32.add (local.get $p) (i32.const 8)))
            (local.set $q (i32.sub (local.get $q) (i32.const 8)))
            (br_if $r (i32.lt_u (local.get $p) (local.get $q))))
          (return (i64.const 0)))))

    ;; min / max
    (local.set $mn (v128.load (i32.sub (local.get $end) (i32.const 16))))
    (local.set $mx (local.get $mn))
    (local.set $p (local.get $a))
    (local.set $q (i32.add (local.get $a) (i32.shl (i32.and (local.get $n) (i32.const -2)) (i32.const 3))))
    (loop $l
      (local.set $vx (v128.load (local.get $p)))
      (local.set $m (i64x2.lt_s (local.get $vx) (local.get $mn)))
      (local.set $mn (v128.bitselect (local.get $vx) (local.get $mn) (local.get $m)))
      (local.set $m (i64x2.gt_s (local.get $vx) (local.get $mx)))
      (local.set $mx (v128.bitselect (local.get $vx) (local.get $mx) (local.get $m)))
      (local.set $p (i32.add (local.get $p) (i32.const 16)))
      (br_if $l (i32.ne (local.get $p) (local.get $q))))
    (local.set $x (i64x2.extract_lane 0 (local.get $mn)))
    (local.set $y (i64x2.extract_lane 1 (local.get $mn)))
    (local.set $min (select (local.get $x) (local.get $y) (i64.lt_s (local.get $x) (local.get $y))))
    (local.set $x (i64x2.extract_lane 0 (local.get $mx)))
    (local.set $y (i64x2.extract_lane 1 (local.get $mx)))
    (local.set $max (select (local.get $x) (local.get $y) (i64.gt_s (local.get $x) (local.get $y))))
    (local.set $bits (i32.sub (i32.const 64)
      (i32.wrap_i64 (i64.clz (i64.sub (local.get $max) (local.get $min))))))

    ;; small relative to the number of radix passes: merge sort
    (if (i32.lt_u (local.get $n)
          (i32.shl (i32.shr_u (i32.add (local.get $bits) (i32.const 7)) (i32.const 3)) (i32.const 6)))
      (then
        (call $ms (local.get $a) (i32.const 16384) (local.get $n) (i32.const 0))
        (return (i64.const 0))))

    ;; digit width
    (local.set $w (select (i32.const 8) (i32.const 11) (i32.lt_u (local.get $n) (i32.const 6000))))
    (local.set $passes (i32.div_u
      (i32.sub (i32.add (local.get $bits) (local.get $w)) (i32.const 1)) (local.get $w)))
    (local.set $w (i32.div_u
      (i32.sub (i32.add (local.get $bits) (local.get $passes)) (i32.const 1)) (local.get $passes)))
    (local.set $tbl (i32.shl (i32.const 4) (local.get $w)))
    (local.set $mask (i32.sub (i32.shl (i32.const 1) (local.get $w)) (i32.const 1)))

    ;; first histogram
    (local.set $h1 (i32.const 0))
    (local.set $h2 (i32.const 8192))
    (memory.fill (i32.const 0) (i32.const 0) (local.get $tbl))
    (local.set $p (local.get $a))
    (loop $l
      (local.set $d (i32.shl
        (i32.and (i32.wrap_i64 (i64.sub (i64.load (local.get $p)) (local.get $min))) (local.get $mask))
        (i32.const 2)))
      (i32.store (local.get $d) (i32.add (i32.load (local.get $d)) (i32.const 1)))
      (local.set $p (i32.add (local.get $p) (i32.const 8)))
      (br_if $l (i32.ne (local.get $p) (local.get $end))))

    ;; one digit covers everything: counting sort, no scratch needed
    (if (i32.and (i32.eq (local.get $passes) (i32.const 1)) (i32.ge_u (local.get $n) (i32.const 1024)))
      (then
        (local.set $p (local.get $a))
        (local.set $d (i32.const 0))
        (local.set $x (local.get $min))
        (loop $l
          (local.set $c (i32.load (local.get $d)))
          (if (local.get $c)
            (then
              (loop $f
                (i64.store (local.get $p) (local.get $x))
                (local.set $p (i32.add (local.get $p) (i32.const 8)))
                (br_if $f (local.tee $c (i32.sub (local.get $c) (i32.const 1)))))))
          (local.set $x (i64.add (local.get $x) (i64.const 1)))
          (local.set $d (i32.add (local.get $d) (i32.const 4)))
          (br_if $l (i32.ne (local.get $d) (local.get $tbl))))
        (return (i64.const 0))))

    (local.set $dst (call $scratch (i32.shl (local.get $n) (i32.const 3))))
    (if (i32.eqz (local.get $dst))
      (then
        (call $heap (local.get $a) (local.get $n))
        (return (i64.const 0))))
    (local.set $src (local.get $a))

    (loop $pass
      ;; counts -> destination addresses
      (local.set $p (local.get $h1))
      (local.set $q (i32.add (local.get $h1) (local.get $tbl)))
      (local.set $d (local.get $dst))
      (loop $l
        (local.set $c (i32.load (local.get $p)))
        (i32.store (local.get $p) (local.get $d))
        (local.set $d (i32.add (local.get $d) (i32.shl (local.get $c) (i32.const 3))))
        (local.set $p (i32.add (local.get $p) (i32.const 4)))
        (br_if $l (i32.ne (local.get $p) (local.get $q))))
      (local.set $p (local.get $src))
      (local.set $end (i32.add (local.get $src) (i32.shl (local.get $n) (i32.const 3))))
      (local.set $passes (i32.sub (local.get $passes) (i32.const 1)))
      (if (local.get $passes)
        (then
          ;; scatter, and build the histogram of the next digit
          (local.set $s2 (i64.add (local.get $s1) (i64.extend_i32_u (local.get $w))))
          (memory.fill (local.get $h2) (i32.const 0) (local.get $tbl))
          (loop $l
            (local.set $x (i64.load (local.get $p)))
            (local.set $k (i64.sub (local.get $x) (local.get $min)))
            (local.set $d (i32.add (local.get $h1) (i32.shl
              (i32.and (i32.wrap_i64 (i64.shr_u (local.get $k) (local.get $s1))) (local.get $mask))
              (i32.const 2))))
            (local.set $c (i32.load (local.get $d)))
            (i64.store (local.get $c) (local.get $x))
            (i32.store (local.get $d) (i32.add (local.get $c) (i32.const 8)))
            (local.set $d (i32.add (local.get $h2) (i32.shl
              (i32.and (i32.wrap_i64 (i64.shr_u (local.get $k) (local.get $s2))) (local.get $mask))
              (i32.const 2))))
            (i32.store (local.get $d) (i32.add (i32.load (local.get $d)) (i32.const 1)))
            (local.set $p (i32.add (local.get $p) (i32.const 8)))
            (br_if $l (i32.ne (local.get $p) (local.get $end))))
          (local.set $s1 (local.get $s2))
          (local.set $c (local.get $h1))
          (local.set $h1 (local.get $h2))
          (local.set $h2 (local.get $c))
          (local.set $c (local.get $src))
          (local.set $src (local.get $dst))
          (local.set $dst (local.get $c))
          (br $pass))))

    ;; last pass: scatter only
    (loop $l
      (local.set $x (i64.load (local.get $p)))
      (local.set $d (i32.add (local.get $h1) (i32.shl
        (i32.and (i32.wrap_i64 (i64.shr_u (i64.sub (local.get $x) (local.get $min)) (local.get $s1))) (local.get $mask))
        (i32.const 2))))
      (local.set $c (i32.load (local.get $d)))
      (i64.store (local.get $c) (local.get $x))
      (i32.store (local.get $d) (i32.add (local.get $c) (i32.const 8)))
      (local.set $p (i32.add (local.get $p) (i32.const 8)))
      (br_if $l (i32.ne (local.get $p) (local.get $end))))
    (if (i32.ne (local.get $dst) (local.get $a))
      (then (memory.copy (local.get $a) (local.get $dst) (i32.shl (local.get $n) (i32.const 3)))))
    (i64.const 0))
)