.class public final LSharedPredicateLifetimes;
.super Ljava/lang/Object;

.field private static trace:I
.field private static faultAt:I
.field private static failure:Ljava/lang/IllegalStateException;

.method private static mark(I)V
    .locals 1
    sget v0, LSharedPredicateLifetimes;->trace:I
    mul-int/lit8 v0, v0, 10
    add-int/2addr v0, p0
    sput v0, LSharedPredicateLifetimes;->trace:I
    sget v0, LSharedPredicateLifetimes;->faultAt:I
    if-ne p0, v0, :done
    sget-object v0, LSharedPredicateLifetimes;->failure:Ljava/lang/IllegalStateException;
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
    invoke-static {v2}, LSharedPredicateLifetimes;->mark(I)V
    const/16 v2, 1
    if-eq v0, v2, :n3
:n1
    const/16 v2, 1
    invoke-static {v2}, LSharedPredicateLifetimes;->mark(I)V
    const/16 v2, 0
    if-eq v0, v2, :n4
:n2
    const/16 v2, 2
    invoke-static {v2}, LSharedPredicateLifetimes;->mark(I)V
    add-int/lit8 v0, v0, -3
    const/16 v2, -1
    if-ge v1, v2, :n3
    goto :n4
:n3
    const/16 v2, 3
    invoke-static {v2}, LSharedPredicateLifetimes;->mark(I)V
:n4
    const/16 v2, 4
    invoke-static {v2}, LSharedPredicateLifetimes;->mark(I)V
:n5
    mul-int/lit8 v0, v0, 11
    add-int/2addr v0, v1
    return v0
.end method
