.class public final LPathGuardReassignedValue;
.super Ljava/lang/Object;

.method static native mark(I)V
.end method

.method public static evaluate(II)I
    .locals 3
    move v0, p0
    move v1, p1
:n0
    const/16 v2, 0
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    sub-int v1, v1, v0
    const/16 v2, -1
    if-ge v1, v2, :n4
:n1
    const/16 v2, 1
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    const/16 v0, 0
    const/16 v2, -4
    if-ge v0, v2, :n5
:n2
    const/16 v2, 2
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    add-int/lit8 v0, v0, -2
    const/16 v2, -4
    if-gt v1, v2, :n4
:n3
    const/16 v2, 3
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    rsub-int/lit8 v1, v1, 0
    const/16 v2, 4
    if-le v1, v2, :n9
    goto :n11
:n4
    const/16 v2, 4
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    xor-int v1, v1, v0
    goto :n9
:n5
    const/16 v2, 5
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    nop
    const/16 v2, 4
    if-eq v0, v2, :n11
    goto :n13
:n6
    const/16 v2, 6
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    nop
    const/16 v2, 4
    if-gt v0, v2, :n8
:n7
    const/16 v2, 7
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    move v0, v1
:n8
    const/16 v2, 8
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    move v0, v1
    const/16 v2, 1
    if-eq v1, v2, :n10
:n9
    const/16 v2, 9
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    mul-int/lit8 v1, v1, 1
    const/16 v2, -1
    if-le v0, v2, :n11
:n10
    const/16 v2, 10
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    nop
    const/16 v2, 4
    if-ne v0, v2, :n14
    goto :n12
:n11
    const/16 v2, 11
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    const/16 v1, -3
:n12
    const/16 v2, 12
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    mul-int/lit8 v0, v0, -1
:n13
    const/16 v2, 13
    invoke-static {v2}, LPathGuardReassignedValue;->mark(I)V
    add-int/lit8 v1, v1, 1
:n14
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0
.end method
