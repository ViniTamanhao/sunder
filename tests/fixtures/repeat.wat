(component
  (import "sunder:demo/storage@0.1.0" (instance $svc
    (export "record-sample" (func (param "sample" u16) (result (result u32))))))
  (alias export $svc "record-sample" (func $rec))
  (core module $mem_mod
    (memory (export "memory") 1))
  (core instance $mem_inst (instantiate $mem_mod))
  (alias core export $mem_inst "memory" (core memory $mem))
  (core func $rec_core (canon lower (func $rec) (memory $mem)))
  (core module $m
    (import "env" "memory" (memory 1))
    (import "env" "rec" (func $rec (param i32 i32)))
    (func (export "run") (param i32) (result i32) (local $n i32)
      (loop
        (call $rec (i32.const 5) (i32.const 0))
        (local.set $n (i32.add (local.get $n) (i32.const 1)))
        br 0)
      unreachable))
  (core instance $env
    (export "memory" (memory $mem))
    (export "rec" (func $rec_core)))
  (core instance $i (instantiate $m (with "env" (instance $env))))
  (func (export "run") (param "sample" u16) (result (result u32))
    (canon lift (core func $i "run") (memory $mem))))
