(component
 (type $r (resource (rep i32)))
 (core func $new (canon resource.new $r))
 (core module $m
 (import "" "new" (func $n (param i32)(result i32)))
 (memory (export "mem") 1)
 (func $start i32.const 5 call $n drop) (start $start)
 (func (export "run") (param i32)(result i32) i32.const 0))
 (core instance $i (instantiate $m (with "" (instance (export "new" (func $new))))))
 (func (export "run") (param "sample" u16)(result (result u32))
 (canon lift (core func $i "run")(memory (core memory $i "mem")))))
