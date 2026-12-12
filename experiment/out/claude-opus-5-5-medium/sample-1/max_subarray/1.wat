(module
  (memory (export "memory") 16)
  ;; Kadane from both ends at once: L = best run ending at the left cursor,
  ;; R = best run starting at the right cursor; they are joined in the middle.
  (func (export "max_subarray") (param $p i32) (param $n i32) (result i64)
    (local $q i32) (local $k i32)
    (local $l i64) (local $r i64)
    (local $bl i64) (local $br i64)
    (local $x i64) (local $y i64)
    (local.set $bl (i64.const -9223372036854775808))
    (local.set $br (i64.const -9223372036854775808))
    (local.set $q
      (i32.sub
        (i32.add (local.get $p) (i32.shl (local.get $n) (i32.const 3)))
        (i32.const 16)))
    (local.set $k (i32.shr_u (local.get $n) (i32.const 2)))
    (if (local.get $k)
      (then
        (loop $loop
          (local.set $x (i64.load (local.get $p)))
          (local.set $y (i64.load offset=8 (local.get $q)))
          (local.set $l
            (select
              (i64.add (local.get $l) (local.get $x))
              (local.get $x)
              (i64.gt_s (local.get $l) (i64.const 0))))
          (local.set $r
            (select
              (i64.add (local.get $r) (local.get $y))
              (local.get $y)
              (i64.gt_s (local.get $r) (i64.const 0))))
          (local.set $bl
            (select (local.get $l) (local.get $bl)
              (i64.gt_s (local.get $l) (local.get $bl))))
          (local.set $br
            (select (local.get $r) (local.get $br)
              (i64.gt_s (local.get $r) (local.get $br))))
          (local.set $x (i64.load offset=8 (local.get $p)))
          (local.set $y (i64.load (local.get $q)))
          (local.set $l
            (select
              (i64.add (local.get $l) (local.get $x))
              (local.get $x)
              (i64.gt_s (local.get $l) (i64.const 0))))
          (local.set $r
            (select
              (i64.add (local.get $r) (local.get $y))
              (local.get $y)
              (i64.gt_s (local.get $r) (i64.const 0))))
          (local.set $bl
            (select (local.get $l) (local.get $bl)
              (i64.gt_s (local.get $l) (local.get $bl))))
          (local.set $br
            (select (local.get $r) (local.get $br)
              (i64.gt_s (local.get $r) (local.get $br))))
          (local.set $p (i32.add (local.get $p) (i32.const 16)))
          (local.set $q (i32.sub (local.get $q) (i32.const 16)))
          (br_if $loop
            (local.tee $k (i32.sub (local.get $k) (i32.const 1)))))))
    ;; one remaining pair
    (if (i32.and (local.get $n) (i32.const 2))
      (then
        (local.set $x (i64.load (local.get $p)))
        (local.set $y (i64.load offset=8 (local.get $q)))
        (local.set $l
          (select
            (i64.add (local.get $l) (local.get $x))
            (local.get $x)
            (i64.gt_s (local.get $l) (i64.const 0))))
        (local.set $r
          (select
            (i64.add (local.get $r) (local.get $y))
            (local.get $y)
            (i64.gt_s (local.get $r) (i64.const 0))))
        (local.set $bl
          (select (local.get $l) (local.get $bl)
            (i64.gt_s (local.get $l) (local.get $bl))))
        (local.set $br
          (select (local.get $r) (local.get $br)
            (i64.gt_s (local.get $r) (local.get $br))))
        (local.set $p (i32.add (local.get $p) (i32.const 8)))))
    ;; middle element goes to the left side
    (if (i32.and (local.get $n) (i32.const 1))
      (then
        (local.set $x (i64.load (local.get $p)))
        (local.set $l
          (select
            (i64.add (local.get $l) (local.get $x))
            (local.get $x)
            (i64.gt_s (local.get $l) (i64.const 0))))
        (local.set $bl
          (select (local.get $l) (local.get $bl)
            (i64.gt_s (local.get $l) (local.get $bl))))))
    ;; run crossing the middle: l + max(r, 0)
    (local.set $l
      (select
        (i64.add (local.get $l) (local.get $r))
        (local.get $l)
        (i64.gt_s (local.get $r) (i64.const 0))))
    (local.set $bl
      (select (local.get $l) (local.get $bl)
        (i64.gt_s (local.get $l) (local.get $bl))))
    (select (local.get $bl) (local.get $br)
      (i64.gt_s (local.get $bl) (local.get $br)))))