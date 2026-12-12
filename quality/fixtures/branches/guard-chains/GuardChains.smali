.class public final LGuardChains;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static continueOrBreak(II)I
    .locals 4
    xor-int v0, p0, p1
    const/4 v1, 0x0
    :goto_0
    const/4 v2, 0x3
    if-ge v1, v2, :cond_4
    const/4 v3, 0x4
    invoke-static {v3, v2}, LGuardChains;->mark(II)I
    move-result v2
    if-ge v2, v0, :cond_0
    xor-int/2addr v0, v0
    goto :goto_1
    :cond_0
    if-ge p0, v0, :cond_3
    const/4 p1, 0x5
    invoke-static {p1, v0}, LGuardChains;->mark(II)I
    move-result p1
    if-ge p1, v0, :cond_1
    goto :goto_2
    :cond_1
    if-ltz p0, :cond_2
    add-int/2addr p0, v0
    :cond_2
    move p1, v0
    :goto_1
    add-int/lit8 v1, v1, 0x1
    goto :goto_0
    :cond_3
    :goto_2
    move p1, v0
    :cond_4
    return p1
.end method

.method public static guarded(II)I
    .locals 4
    xor-int v0, p0, p1
    const/4 v1, 0x0
    :goto_0
    const/4 v2, 0x3
    if-ge v1, v2, :cond_4
    xor-int/2addr p1, p1
    const/4 v3, 0x4
    invoke-static {v3, v2}, LGuardChains;->mark(II)I
    move-result v3
    if-ge v3, v0, :cond_0
    invoke-static {v2, v0}, LGuardChains;->mark(II)I
    move-result v2
    xor-int/2addr v0, v2
    goto :goto_2
    :cond_0
    if-ge p0, v0, :cond_3
    const/4 p1, 0x5
    invoke-static {p1, v0}, LGuardChains;->mark(II)I
    move-result p1
    if-ge p1, v0, :cond_1
    goto :goto_3
    :cond_1
    const/4 p1, -0x1
    if-lt p0, p1, :cond_2
    const/4 p1, 0x6
    invoke-static {p1, v0}, LGuardChains;->mark(II)I
    move-result p1
    add-int/2addr p0, p1
    goto :goto_1
    :cond_2
    const/16 p1, 0x8
    invoke-static {p1, p0}, LGuardChains;->mark(II)I
    move-result p1
    const/16 v2, 0x9
    invoke-static {v2, p0}, LGuardChains;->mark(II)I
    move-result v2
    add-int/2addr p1, v2
    sub-int/2addr p0, p1
    :goto_1
    move p1, v0
    :goto_2
    add-int/lit8 v1, v1, 0x1
    goto :goto_0
    :cond_3
    :goto_3
    move p1, v0
    :cond_4
    const/4 v0, 0x1
    invoke-static {v0, p0}, LGuardChains;->mark(II)I
    move-result p0
    const/4 v0, 0x2
    invoke-static {v0, p1}, LGuardChains;->mark(II)I
    move-result p1
    add-int/2addr p0, p1
    return p0
.end method

.method public static intervening(II)I
    .locals 1
    if-ne p0, p1, :cond_0
    return p1
    :cond_0
    const/4 v0, 0x3
    if-ne p0, v0, :cond_1
    const/16 p1, 0x8
    invoke-static {p1, p0}, LGuardChains;->mark(II)I
    move-result p0
    return p0
    :cond_1
    if-eq p1, p0, :cond_2
    const/4 p1, -0x1
    goto :goto_0
    :cond_2
    const/16 p1, 0xb
    invoke-static {p1, p0}, LGuardChains;->mark(II)I
    move-result p1
    :goto_0
    mul-int/lit8 p0, p0, 0x15
    add-int/2addr p0, p1
    return p0
.end method
