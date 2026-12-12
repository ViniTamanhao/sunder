(component
  (import "sunder:demo/protected-kv@0.1.0" (instance $kv
    (type $err (enum "permission-denied"))
    (export "error-code" (type $err_t (eq $err)))
    (export "put" (func (param "key" u32) (param "value" u32) (result (result (error $err_t)))))))
  (alias export $kv "put" (func $put))
  (core module $mem_mod
    (memory (export "memory") 1))
  (core instance $mem_inst (instantiate $mem_mod))
  (alias core export $mem_inst "memory" (core memory $mem))
  (core func $put_core (canon lower (func $put) (memory $mem)))
  (core module $m
    (import "env" "memory" (memory 1))
    (import "env" "put" (func $put (param i32 i32 i32)))
    (func (export "run") (param i32) (result i32) (local $n i32)
      (loop
        (call $put (local.get $n) (i32.const 42) (i32.const 0))
        (local.set $n (i32.add (local.get $n) (i32.const 1)))
        br 0)
      unreachable))
  (core instance $env
    (export "memory" (memory $mem))
    (export "put" (func $put_core)))
  (core instance $i (instantiate $m (with "env" (instance $env))))
  (func (export "run") (param "sample" u16) (result (result u32))
    (canon lift (core func $i "run") (memory $mem))))
