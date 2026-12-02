# CLang to ASM mapping

this file contains uint32 or unsigned int

| CLang | ASM |
| --- | --- |
| load_id | [load id](#load-id) |
| load_id_to_t1 | [load id to t1](#load-id-to-t1) |
| load_id_from_stack | [load id from stack](#load-id-from-stack) |
| load_value_from_memory_to_register | [load value from memory to register](#load-value-from-memory-to-register) |
| return_int | [return int](#return-int) |
| load_address_to_reg | [load address to register](#load-address-to-register) |
| add | [add operation](#add-operation) |
| sub | [sub operation](#sub-operation) |
| mul | [mul operation](#mul-operation) |
| div | [div operation](#div-operation) |
| rem | [rem operation](#rem-operation) |
| sll | [sll operation](#sll-operation) |
| srl | [srl operation](#srl-operation) |
| neg_no_save | [neg_no_save](#neg_no_save) |
| bitwise_not | [bitwise_not](#bitwise_not) |
| greater_branch | [greater_branch](#greater_branch) |
| less_branch | [less_branch](#less_branch) |
| greater_equal_branch | [greater_equal_branch](#greater_equal_branch) |
| less_equal_branch | [less_equal_branch](#less_equal_branch) |
| add_assign | [add assign template](#add-assign-template) |
| mul_assign | [mul assign template](#mul-assign-template) |
| div_assign | [div assign template](#div-assign-template) |
| mod_assign | [mod assign template](#mod-assign-template) |
| sub_assign | [sub assign template](#sub-assign-template) |
| left_assign | [left assign template](#left-assign-template) |
| right_assign | [right assign template](#right-assign-template) |
| and_assign | [and assign template](#and-assign-template) |
| xor_assign | [xor assign template](#xor-assign-template) |
| or_assign | [or assign template](#or-assign-template) |
| add_assign_no_reg | [add assign no reg template](#add-assign-no-reg-template) |
| mul_assign_no_reg | [mul assign no reg template](#mul-assign-no-reg-template) |
| div_assign_no_reg | [div assign no reg template](#div-assign-no-reg-template) |
| mod_assign_no_reg | [mod assign no reg template](#mod-assign-no-reg-template) |
| sub_assign_no_reg | [sub assign no reg template](#sub-assign-no-reg-template) |
| left_assign_no_reg | [left assign no reg template](#left-assign-no-reg-template) |
| right_assign_no_reg | [right assign no reg template](#right-assign-no-reg-template) |
| and_assign_no_reg | [and assign no reg template](#and-assign-no-reg-template) |
| xor_assign_no_reg | [xor assign no reg template](#xor-assign-no-reg-template) |
| or_assign_no_reg | [or assign no reg template](#or-assign-no-reg-template) |
| save_value_to_address | [save value to address](#save-value-to-address) |
| set_local_variable_to_stack | [set local variable to stack](#set-local-variable-to-stack) |
| push_local_varialbe_with_value_to_stack | [push local varialbe with value to stack](#push-local-varialbe-with-value-to-stack) |
| save_local_variable_value | [save local variable value](#save-local-variable-value) |
| dereference | [dereference](#dereference) |

## load id from stack

- output: t0

load an id's address from stack to a register (e.g. t0). Because the load is always inside a function, so use fp instead of sp

```asm
    .text 
    addi t0, fp, 144
```

## load value from memory to register

load value from memory to register using frame pointer (fp) and offset

- output: t0

```asm
    .text
    lwu t0, 144(fp)

```

## load id

- output: t0
- input labels: labelx

load an id's address to a register

```asm
    .text 
    __label_load_id:
    la t0, labelx
```

## load id to t1

load id's value as uint to register t1

- output: t1
- impacted_regs: t0

```asm
    .text
    __label_load_id_to_t1:
    la t0, labelx
    lwu t1, 0(t0)
```

## return int

return int like (return i)

```asm
    .text
    __label__return_int:
    la t0, labelx
    lwu a0, 0(t0)
```

## load address to register

load int from t0's address to t1 register

- input: t0
- output: t1

```asm
    .text 
    lwu t1, 0(t0)
```

## add operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_add_operation:
    addw t2, t0, t1
    slli t2, t2, 32
    srli t2, t2, 32
```

## sub operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_sub_operation:
    subw t2, t0, t1
    slli t2, t2, 32
    srli t2, t2, 32
```

## mul operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_mul_operation:
    mulw t2, t0, t1
    slli t2, t2, 32
    srli t2, t2, 32
```

## div operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_div_operation:
    divuw t2, t0, t1
    slli t2, t2, 32
    srli t2, t2, 32
```

## rem operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_rem_operation:
    remuw t2, t0, t1
    slli t2, t2, 32
    srli t2, t2, 32
```

## sll operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_sll_operation:
    sllw t2, t0, t1
    slli t2, t2, 32
    srli t2, t2, 32
```

## srl operation

- input: t0, t1
- output: t2

```asm
    .text 
    ___label_srl_operation:
    srlw t2, t0, t1
    slli t2, t2, 32
    srli t2, t2, 32
```

## neg_no_save

- input: t1
- output: t0

```asm
    .text
    subw t0, x0, t1
    slli t0, t0, 32
    srli t0, t0, 32
```

## bitwise_not

- input : t0
- output: t1

```asm
    .text
    __label_bitwise_not_template:
    xori t1, t0, -1
    slli t1, t1, 32
    srli t1, t1, 32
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

handle the add assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__add_assign_template:
    lwu t0, 0(t1)
    addw t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## add assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__add_assign_no_reg_template:
    addw t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## mul assign template

handle the mul assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__mul_assign_template:
    lwu t0, 0(t1)
    mulw t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## mul assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__mul_no_reg_assign_template:
    mulw t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## div assign template

handle the div assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__div_assign_template:
    lwu t0, 0(t1)
    divuw t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## div assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__div_no_reg_assign_template:
    divuw t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## mod assign template

handle the rem assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__rem_assign_template:
    lwu t0, 0(t1)
    remuw t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## mod assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__rem_no_reg_assign_template:
    remuw t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## sub assign template

handle the sub assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__sub_assign_template:
    lwu t0, 0(t1)
    subw t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## sub assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__sub_no_reg_assign_template:
    subw t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## left assign template

handle the left assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__left_assign_template:
    lwu t0, 0(t1)
    sllw t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## left assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__left_no_reg_assign_template:
    sllw t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## right assign template

handle the right assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__right_assign_template:
    lwu t0, 0(t1)
    srlw t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## right assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__right_no_reg_assign_template:
    srlw t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## and assign template

handle the and assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__and_assign_template:
    lwu t0, 0(t1)
    and t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## xor assign template

handle the xor assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__xor_assign_template:
    lwu t0, 0(t1)
    xor t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## or assign template

handle the or assgin operator, the t1 is the address of the j, and the value of i (or constant 2) is loaded to t2

- input: t1, t2
- output: t0

```asm
    .text
    __label__or_assign_template:
    lwu t0, 0(t1)
    or t0, t0, t2
    sw t0, 0(t1)
    slli t0, t0, 32
    srli t0, t0, 32
```

## and assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__and_no_reg_assign_template:
    and t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## xor assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__xor_no_reg_assign_template:
    xor t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## or assign no reg template

- input: t0, t2
- output: t0

```asm
    .text
    __label__or_no_reg_assign_template:
    or t0, t0, t2
    slli t0, t0, 32
    srli t0, t0, 32
```

## save value to address

- input : t1, t0
- output: t0

```asm
    .text 
    sw t0, 0(t1)
```

## set local variable to stack

```asm
    .text
    sw x0, fp, 144
```

## push local varialbe with value to stack

- input: t0, t1

```asm
    .text
    pushby t1, t0
```

## save local variable value

- input: t0

```asm
    .text
    sw t0, 144(fp)
```

## dereference

deference a value, the input is register holding an address, and the output holds the value of the address

- input: t0
- output: t1

```asm
    .text 
    lwu t1, 0(t0)
```
