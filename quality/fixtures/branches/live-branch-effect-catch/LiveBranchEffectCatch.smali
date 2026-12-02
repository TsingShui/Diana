.class public final LLiveBranchEffectCatch;
.super Ljava/lang/Object;

.method static native mark(I)V
.end method

.method public static route(II)I
    .locals 4
    move v0, p0
    move v1, p1

    const/16 v2, 0
    invoke-static {v2}, LLiveBranchEffectCatch;->mark(I)V
    rsub-int/lit8 v1, v1, 0
    const/16 v2, 1
    if-eq v0, v2, :shared_effect

    const/16 v2, 1
    invoke-static {v2}, LLiveBranchEffectCatch;->mark(I)V
    mul-int/lit8 v1, v1, -1
    const/16 v2, 2
    invoke-static {v2}, LLiveBranchEffectCatch;->mark(I)V
    nop
    const/16 v2, 0
    if-eq v0, v2, :finish

    const/16 v2, 3
    invoke-static {v2}, LLiveBranchEffectCatch;->mark(I)V
    add-int/lit8 v0, v0, -3
    const/16 v2, -1
    if-ge v1, v2, :shared_effect
    goto :finish

  :shared_effect
    const/16 v2, 4
  :try_start
    invoke-static {v2}, LLiveBranchEffectCatch;->mark(I)V
  :try_end
    .catch Ljava/lang/IllegalStateException; {:try_start .. :try_end} :record_fault
    nop

  :finish
    const/16 v2, 5
    invoke-static {v2}, LLiveBranchEffectCatch;->mark(I)V
    nop
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0

  :record_fault
    move-exception v3
    const/16 v2, 6
    invoke-static {v2}, LLiveBranchEffectCatch;->mark(I)V
    throw v3
.end method
