.class public final LReturnAcrossUpdate;
.super Ljava/lang/Object;

.field private static trace:I
.field private static faultAt:I
.field private static failure:Ljava/lang/IllegalStateException;

.method private static mark(I)V
    .locals 1
    sget v0, LReturnAcrossUpdate;->trace:I
    mul-int/lit8 v0, v0, 10
    add-int/2addr v0, p0
    sput v0, LReturnAcrossUpdate;->trace:I
    sget v0, LReturnAcrossUpdate;->faultAt:I
    if-ne p0, v0, :done
    sget-object v0, LReturnAcrossUpdate;->failure:Ljava/lang/IllegalStateException;
    throw v0
    :done
    return-void
.end method

.method public static route(II)I
    .locals 3
    move v0, p0
    move v1, p1
:n0
    const/16 v2, 0
    invoke-static {v2}, LReturnAcrossUpdate;->mark(I)V
    xor-int v1, v1, v0
    const/16 v2, -4
    if-ge v0, v2, :n6
:n1
    const/16 v2, 1
    invoke-static {v2}, LReturnAcrossUpdate;->mark(I)V
    sub-int v1, v1, v0
    const/16 v2, -1
    if-eq v0, v2, :n9
:n2
    const/16 v2, 2
    invoke-static {v2}, LReturnAcrossUpdate;->mark(I)V
    xor-int v0, v0, v1
    const/16 v2, -4
    if-ge v0, v2, :n6
    goto :n7
:n6
    const/16 v2, 6
    invoke-static {v2}, LReturnAcrossUpdate;->mark(I)V
    xor-int v0, v0, v1
    const/16 v2, 4
    if-lt v0, v2, :n9
:n7
    const/16 v2, 7
    invoke-static {v2}, LReturnAcrossUpdate;->mark(I)V
    move v1, v0
    const/16 v2, 0
    if-ge v0, v2, :n10
:n8
    const/16 v2, 8
    invoke-static {v2}, LReturnAcrossUpdate;->mark(I)V
    add-int/lit8 v0, v0, 2
    const/16 v2, 0
    if-ne v0, v2, :n10
:n9
    const/16 v2, 9
    invoke-static {v2}, LReturnAcrossUpdate;->mark(I)V
    rsub-int/lit8 v0, v0, -3
:n10
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0
.end method
