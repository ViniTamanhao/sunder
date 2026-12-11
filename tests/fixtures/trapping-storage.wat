(component
  (core module $m
    (memory (export "memory") 1)
    (func (export "record") (param i32) (result i32) unreachable))
  (core instance $i (instantiate $m))
  (func $record (param "sample" u16) (result (result u32))
    (canon lift (core func $i "record") (memory (core memory $i "memory"))))
  (instance $service (export "record-sample" (func $record)))
  (export "sunder:demo/storage@0.1.0" (instance $service)))
