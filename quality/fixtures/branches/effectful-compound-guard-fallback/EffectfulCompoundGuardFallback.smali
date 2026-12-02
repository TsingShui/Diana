.class public final LEffectfulCompoundGuardFallback;
.super Ljava/lang/Object;

.method static native allow(I)Z
.end method

.method static native mark(I)V
.end method

.method public static evaluate(II)I
    .locals 4
    move v0, p0
    move v1, p1
:n0
    const/16 v2, 0
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    const/16 v1, -3
    const/16 v2, 4
    if-lt v0, v2, :n7
:n1
    const/16 v2, 1
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    sub-int v0, v0, v1
    invoke-static {p1}, LEffectfulCompoundGuardFallback;->allow(I)Z
    move-result v3
    if-nez v3, :n4
    const/16 v2, -1
    if-ne v1, v2, :n4
:n2
    const/16 v2, 2
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    rsub-int/lit8 v0, v0, 0
    const/16 v2, 4
    if-ne v0, v2, :n5
:n3
    const/16 v2, 3
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    move v0, v1
    const/16 v2, -4
    if-gt v1, v2, :n9
:n4
    const/16 v2, 4
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    rsub-int/lit8 v0, v0, -3
    const/16 v2, 1
    if-lt v1, v2, :n8
    goto :n9
:n5
    const/16 v2, 5
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    mul-int/lit8 v1, v1, 2
:n6
    const/16 v2, 6
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    xor-int v0, v0, v1
    const/16 v2, -1
    if-ne v1, v2, :n9
:n7
    const/16 v2, 7
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    mul-int/lit8 v1, v1, 3
    const/16 v2, 1
    if-eq v0, v2, :n9
    goto :n10
:n8
    const/16 v2, 8
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    const/16 v1, 0
:n9
    const/16 v2, 9
    invoke-static {v2}, LEffectfulCompoundGuardFallback;->mark(I)V
    nop
:n10
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0
.end method
