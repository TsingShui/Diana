.class public final LPredicateValueLifetime;
.super Ljava/lang/Object;

.field private static trace:I
.field private static faultAt:I
.field private static failure:Ljava/lang/IllegalStateException;

.method private static mark(I)V
    .locals 1
    sget v0, LPredicateValueLifetime;->trace:I
    mul-int/lit8 v0, v0, 10
    add-int/2addr v0, p0
    sput v0, LPredicateValueLifetime;->trace:I
    sget v0, LPredicateValueLifetime;->faultAt:I
    if-ne p0, v0, :done
    sget-object v0, LPredicateValueLifetime;->failure:Ljava/lang/IllegalStateException;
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
    invoke-static {v2}, LPredicateValueLifetime;->mark(I)V
    xor-int v0, v0, v1
    const/16 v2, -4
    if-lt v0, v2, :n2
:n1
    const/16 v2, 1
    invoke-static {v2}, LPredicateValueLifetime;->mark(I)V
    add-int/lit8 v0, v0, -1
    const/16 v2, 0
    if-eq v1, v2, :n2
    goto :n3
:n2
    const/16 v2, 2
    invoke-static {v2}, LPredicateValueLifetime;->mark(I)V
:n3
    const/16 v2, 3
    invoke-static {v2}, LPredicateValueLifetime;->mark(I)V
:n4
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0
.end method
