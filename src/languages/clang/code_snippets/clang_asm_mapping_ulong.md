# CLang to ASM mapping

this file contains unsigned long (64-bit unsigned integer) snippets

| CLang | ASM |
| --- | --- |
| load_id | [load id](#load-id) |
| load_id_to_t1 | [load id to t1](#load-id-to-t1) |
| load_id_from_stack | [load id from stack](#load-id-from-stack) |
| load_value_from_memory_to_register | [load value from memory to register](#load-value-from-memory-to-register) |
| return_int | [return int](#return-int) |
| load_address_to_reg | [load address to register](#load-address-to-register) |
| div | [div operation](#div-operation) |
| rem | [rem operation](#rem-operation) |
| srl | [srl operation](#srl-operation) |
| greater_branch | [greater_branch](#greater_branch) |
| less_branch | [less_branch](#less_branch) |
| greater_equal_branch | [greater_equal_branch](#greater_equal_branch) |
| less_equal_branch | [less_equal_branch](#less_equal_branch) |
| add_assign | [add assign template](#add-assign-template) |
| mul_assign | [mul assign template](#mul-assign-template) |
| div_assign | [div assign template](#div-assign-template) |
| div_assign_no_reg | [div assign no reg template](#div-assign-no-reg-template) |
| mod_assign | [mod assign template](#mod-assign-template) |
| mod_assign_no_reg | [mod assign no reg template](#mod-assign-no-reg-template) |
| sub_assign | [sub assign template](#sub-assign-template) |
| left_assign | [left assign template](#left-assign-template) |
| right_assign | [right assign template](#right-assign-template) |
| and_assign | [and assign template](#and-assign-template) |
| xor_assign | [xor assign template](#xor-assign-template) |
| or_assign | [or assign template](#or-assign-template) |
| save_value_to_address | [save value to address](#save-value-to-address) |
| dereference | [dereference](#dereference) |
| set_local_variable_to_stack | [set local variable to stack](#set-local-variable-to-stack) |
| push_local_varialbe_with_value_to_stack | [push local varialbe with value to stack](#push-local-varialbe-with-value-to-stack) |
| save_local_variable_value | [save local variable value](#save-local-variable-value) |

## load id from stack

- output: t0

```asm
    .text 
    addi t0, fp, 144
```

## load value from memory to register

- output: t0

```asm
    .text
    ld t0, 144(fp)
```

## load id

- output: t0
- input labels: labelx

```asm
    .text 
    __label_load_id:
    la t0, labelx
```

## load id to t1

- output: t1
- impacted_regs: t0

```asm
    .text
    __label_load_id_to_t1:
    la t0, labelx
    ld t1, 0(t0)
```

## return int

```asm
    .text
    __label__return_int:
    la t0, labelx
    ld a0, 0(t0)
```

## load address to register

- input: t0
- output: t1

```asm
    .text 
    ld t1, 0(t0)
```

## div operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_div_operation:
    divu t2, t0, t1
```

## rem operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_rem_operation:
    remu t2, t0, t1
```

## srl operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_srl_operation:
    srl t2, t0, t1
```

## greater_branch

- input: t0, t1
- output: t2

```asm
    .text
    mv t2, x0
    bgeu t1, t0, __end__greater
    addi t2, t2, 1
    __end__greater:
```

## less_branch

- input: t0, t1
- output: t2

```asm
    .text
    mv t2, x0
    bgeu t0, t1, __end__less
    addi t2, t2, 1
    __end__less:
```

## greater_equal_branch

- input: t0, t1
- output: t2

```asm
    .text
    mv t2, x0
    bltu t0, t1, __end__greater_equal
    addi t2, t2, 1
    __end__greater_equal:
```

## less_equal_branch

- input: t0, t1
- output: t2

```asm
    .text
    mv t2, x0
    bltu t1, t0, __end__less_equal
    addi t2, t2, 1
    __end__less_equal:
```

## add assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__add_assign_template:
    ld t0, 0(t1)
    add t0, t0, t2
    sd t0, 0(t1)
```

## mul assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__mul_assign_template:
    ld t0, 0(t1)
    mul t0, t0, t2
    sd t0, 0(t1)
```

## div assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__div_assign_template:
    ld t0, 0(t1)
    divu t0, t0, t2
    sd t0, 0(t1)
```

## div assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__div_no_reg_assign_template:
    divu t0, t0, t2
```

## mod assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__rem_assign_template:
    ld t0, 0(t1)
    remu t0, t0, t2
    sd t0, 0(t1)
```

## mod assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__rem_no_reg_assign_template:
    remu t0, t0, t2
```

## sub assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__sub_assign_template:
    ld t0, 0(t1)
    sub t0, t0, t2
    sd t0, 0(t1)
```

## left assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__left_assign_template:
    ld t0, 0(t1)
    sll t0, t0, t2
    sd t0, 0(t1)
```

## right assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__right_assign_template:
    ld t0, 0(t1)
    srl t0, t0, t2
    sd t0, 0(t1)
```

## and assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__and_assign_template:
    ld t0, 0(t1)
    and t0, t0, t2
    sd t0, 0(t1)
```

## xor assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__xor_assign_template:
    ld t0, 0(t1)
    xor t0, t0, t2
    sd t0, 0(t1)
```

## or assign template

- input: t1, t2
- output: t0

```asm
    .text
    __label__or_assign_template:
    ld t0, 0(t1)
    or t0, t0, t2
    sd t0, 0(t1)
```

## save value to address

- input : t1, t0
- output: t0

```asm
    .text 
    sd t0, 0(t1)
```

## dereference

- input: t0
- output: t1

```asm
    .text 
    ld t1, 0(t0)
```

## set local variable to stack

```asm
    .text
    sd x0, fp, 144
```

## push local varialbe with value to stack

- input: t0, t1

```asm
    .text
    addi t1, t1, -8
    sd t0, 0(t1)
```

## save local variable value

- input: t0

```asm
    .text
    sd t0, 144(fp)
```
