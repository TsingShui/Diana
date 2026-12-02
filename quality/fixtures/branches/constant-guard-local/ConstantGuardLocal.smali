.class public final LConstantGuardLocal;
.super Ljava/lang/Object;

.method static native mark(I)V
.end method

.method public static evaluate(II)I
    .locals 3
    move v0, p0
    move v1, p1
    const/16 v2, 0
    invoke-static {v2}, LConstantGuardLocal;->mark(I)V
    const/16 v1, 0
    const/16 v2, 0
    if-lt v0, v2, :finish

    const/16 v2, 1
    invoke-static {v2}, LConstantGuardLocal;->mark(I)V
    nop
    const/16 v2, -1
    if-ne v1, v2, :finish

    const/16 v2, 2
    invoke-static {v2}, LConstantGuardLocal;->mark(I)V
    rsub-int/lit8 v0, v0, 0
    const/16 v2, 0
    if-ne v0, v2, :negated_nonzero
    goto :finish

    :negated_nonzero
    const/16 v2, 3
    invoke-static {v2}, LConstantGuardLocal;->mark(I)V
    nop

    :finish
    const/16 v2, 4
    invoke-static {v2}, LConstantGuardLocal;->mark(I)V
    nop
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0
.end method
