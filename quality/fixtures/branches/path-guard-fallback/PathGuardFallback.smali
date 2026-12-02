.class public final LPathGuardFallback;
.super Ljava/lang/Object;

.method static native mark(I)V
.end method

.method public static evaluate(II)I
    .locals 3
    move v0, p0
    move v1, p1
:n0
    const/16 v2, 0
    invoke-static {v2}, LPathGuardFallback;->mark(I)V
    xor-int v0, v0, v1
    const/16 v2, 4
    if-ne v1, v2, :n5
:n1
    const/16 v2, 1
    invoke-static {v2}, LPathGuardFallback;->mark(I)V
    mul-int/lit8 v0, v0, 3
    const/16 v2, 4
    if-ne v1, v2, :n4
:n2
    const/16 v2, 2
    invoke-static {v2}, LPathGuardFallback;->mark(I)V
    const/16 v0, 0
:n3
    const/16 v2, 3
    invoke-static {v2}, LPathGuardFallback;->mark(I)V
    add-int/lit8 v0, v0, 2
    const/16 v2, 1
    if-ge v0, v2, :n6
:n4
    const/16 v2, 4
    invoke-static {v2}, LPathGuardFallback;->mark(I)V
    move v1, v0
    const/16 v2, -1
    if-eq v0, v2, :n6
:n5
    const/16 v2, 5
    invoke-static {v2}, LPathGuardFallback;->mark(I)V
    mul-int/lit8 v1, v1, -2
:n6
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0
.end method
