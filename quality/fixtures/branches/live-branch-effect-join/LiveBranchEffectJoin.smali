.class public final LLiveBranchEffectJoin;
.super Ljava/lang/Object;

.method static native mark(I)V
.end method

.method public static route(II)I
    .locals 3
    move v0, p0
    move v1, p1

    const/16 v2, 0
    invoke-static {v2}, LLiveBranchEffectJoin;->mark(I)V
    rsub-int/lit8 v1, v1, 0
    const/16 v2, 1
    if-eq v0, v2, :shared_effect

    const/16 v2, 1
    invoke-static {v2}, LLiveBranchEffectJoin;->mark(I)V
    mul-int/lit8 v1, v1, -1
    const/16 v2, 2
    invoke-static {v2}, LLiveBranchEffectJoin;->mark(I)V
    nop
    const/16 v2, 0
    if-eq v0, v2, :finish

    const/16 v2, 3
    invoke-static {v2}, LLiveBranchEffectJoin;->mark(I)V
    add-int/lit8 v0, v0, -3
    const/16 v2, -1
    if-ge v1, v2, :shared_effect
    goto :finish

  :shared_effect
    const/16 v2, 4
    invoke-static {v2}, LLiveBranchEffectJoin;->mark(I)V
    nop

  :finish
    const/16 v2, 5
    invoke-static {v2}, LLiveBranchEffectJoin;->mark(I)V
    nop
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0
.end method
