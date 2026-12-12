.class public final LGuardChainsProtected;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static compose(II)I
    .locals 5
    const/4 v0, 0x3
    const/4 v1, 0x0
    if-le p1, p0, :cond_0
    mul-int/lit8 v2, p1, 0x0
    add-int/2addr v2, p1
    goto :goto_1
    :cond_0
    const/4 v2, 0x1
    :try_start_0
    invoke-static {v2, v0}, LGuardChainsProtected;->mark(II)I
    move-result v2
    const/4 v3, 0x2
    invoke-static {v3, v1}, LGuardChainsProtected;->mark(II)I
    move-result v3
    if-eq v2, v3, :cond_2
    if-le p1, p0, :cond_2
    if-lez p1, :cond_1
    const/4 v2, 0x5
    invoke-static {v2, p1}, LGuardChainsProtected;->mark(II)I
    move-result v2
    goto :goto_0
    :cond_1
    move v2, p0
    goto :goto_0
    :cond_2
    move v2, p1
    :goto_0
    const/4 v3, 0x7
    invoke-static {v3, v2}, LGuardChainsProtected;->mark(II)I
    move-result v2
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    move v4, v2
    move v2, p1
    move p1, v4
    :goto_1
    :try_start_1
    invoke-static {v0, v1}, LGuardChainsProtected;->mark(II)I
    move-result v0
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    sub-int/2addr p0, v0
    goto :goto_3
    :catch_0
    move-exception v0
    move v0, p1
    move p1, v2
    goto :goto_2
    :catch_1
    move-exception v0
    move v0, p1
    :goto_2
    const/4 v1, 0x4
    invoke-static {v1, v0}, LGuardChainsProtected;->mark(II)I
    move-result v1
    xor-int v2, p1, v1
    move p1, v0
    :goto_3
    add-int/2addr p0, p1
    add-int/2addr p0, v2
    return p0
.end method

.method public static reversed(II)I
    .locals 3
    const/16 v0, 0x10
    const/4 v1, 0x3
    if-le v1, p1, :cond_0
    const/4 v1, 0x6
    :try_start_0
    invoke-static {v1, p1}, LGuardChainsProtected;->mark(II)I
    move-result v1
    mul-int/2addr v1, p0
    goto :goto_0
    :cond_0
    invoke-static {v1, p1}, LGuardChainsProtected;->mark(II)I
    move-result v2
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_1
    mul-int/2addr v1, v2
    :goto_0
    const/4 v2, 0x1
    if-ne v1, v2, :cond_4
    if-ne v1, p1, :cond_1
    goto :goto_2
    :cond_1
    if-eq p1, p0, :cond_3
    if-eq p1, v1, :cond_2
    const/4 p1, -0x1
    goto :goto_1
    :cond_2
    const/16 p1, 0xb
    :try_start_1
    invoke-static {p1, p0}, LGuardChainsProtected;->mark(II)I
    move-result p1
    add-int/2addr p1, v2
    goto :goto_1
    :cond_3
    const/16 v2, 0xf
    invoke-static {v2, p0}, LGuardChainsProtected;->mark(II)I
    move-result p0
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    :goto_1
    mul-int/lit8 p0, p0, 0x15
    mul-int/lit8 v2, v1, 0x2
    add-int/2addr p0, v2
    add-int/2addr p0, p1
    invoke-static {v0, v1}, LGuardChainsProtected;->mark(II)I
    return p0
    :catchall_0
    move-exception p0
    move p1, v1
    goto :goto_3
    :cond_4
    :goto_2
    invoke-static {v0, v1}, LGuardChainsProtected;->mark(II)I
    return v2
    :catchall_1
    move-exception p0
    :goto_3
    invoke-static {v0, p1}, LGuardChainsProtected;->mark(II)I
    throw p0
.end method

.method public static alternative(II)I
    .locals 6
    const/4 v0, 0x1
    invoke-static {v0, v0}, LGuardChainsProtected;->mark(II)I
    move-result v0
    const/4 v1, -0x1
    mul-int/2addr v0, v1
    add-int/lit8 v2, p1, 0x1
    sub-int/2addr v0, v2
    const/16 v2, 0xb
    const/4 v3, 0x6
    if-ge v0, p0, :cond_2
    const/4 v4, 0x7
    :try_start_0
    invoke-static {v4, p1}, LGuardChainsProtected;->mark(II)I
    move-result v4
    if-eq v4, v1, :cond_0
    goto :goto_1
    :cond_0
    if-gt p0, v0, :cond_1
    if-gt p0, p1, :cond_1
    const/16 v4, 0x9
    const/4 v5, 0x3
    invoke-static {v4, v5}, LGuardChainsProtected;->mark(II)I
    move-result v4
    xor-int/2addr v0, v4
    sub-int/2addr p0, v0
    goto :goto_0
    :cond_1
    sub-int/2addr p1, p0
    :goto_0
    const/4 v0, 0x2
    invoke-static {v0, p1}, LGuardChainsProtected;->mark(II)I
    move-result v0
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    sub-int/2addr v0, p1
    rsub-int/lit8 p1, v0, -0x1
    :cond_2
    :goto_1
    invoke-static {v3, v1}, LGuardChainsProtected;->mark(II)I
    invoke-static {v2, p0}, LGuardChainsProtected;->mark(II)I
    return p1
    :catchall_0
    move-exception p1
    invoke-static {v3, v1}, LGuardChainsProtected;->mark(II)I
    invoke-static {v2, p0}, LGuardChainsProtected;->mark(II)I
    throw p1
.end method
