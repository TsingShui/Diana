.class public final LWrappedEntryPredicateFault;
.super Ljava/lang/Object;

.method static native mark(I)V
.end method

.method public static evaluate(II)I
    .locals 3
    move v0, p0
    move v1, p1
:n0
    const/16 v2, 0
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    xor-int v0, v0, v1
    const/16 v2, 0
    if-lt v0, v2, :n4
:n1
    const/16 v2, 1
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    mul-int/lit8 v0, v0, 3
    const/16 v2, -1
    if-gt v0, v2, :n8
:n2
    const/16 v2, 2
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    const/16 v0, 2
:n3
    const/16 v2, 3
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    rsub-int/lit8 v0, v0, -1
    const/16 v2, -4
    if-lt v1, v2, :n10
:n4
    const/16 v2, 4
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    nop
    const/16 v2, -4
    if-ge v1, v2, :n12
    goto :n10
:n5
    const/16 v2, 5
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    xor-int v1, v1, v0
    const/16 v2, -1
    if-ge v1, v2, :n8
    goto :n12
:n6
    const/16 v2, 6
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    sub-int v1, v1, v0
    const/16 v2, 0
    if-gt v1, v2, :n9
:n7
    const/16 v2, 7
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    const/16 v0, 1
    const/16 v2, 1
    if-lt v0, v2, :n10
:n8
    const/16 v2, 8
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    move v0, v1
:n9
    const/16 v2, 9
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    add-int/lit8 v1, v1, -1
    const/16 v2, 12
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
:n10
    const/16 v2, 10
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    rsub-int/lit8 v1, v1, -3
    const/16 v2, 0
    if-lt v1, v2, :n12
:n11
    const/16 v2, 11
    invoke-static {v2}, LWrappedEntryPredicateFault;->mark(I)V
    move v0, v1
:n12
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0
.end method
