.class public final LComparisonEdgesProtected;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static unequal(II)I
    .locals 5
    xor-int v0, p0, p1
    const/4 v1, 0x6
    const/4 v2, 0x0
    const/16 v3, 0xf
    const/16 v4, 0x9
    :try_start_0
    invoke-static {v1, v2}, LComparisonEdgesProtected;->mark(II)I
    move-result v1
    sub-int/2addr p1, v1
    if-eq p1, v0, :cond_0
    if-ne p1, v0, :cond_0
    const/16 v1, 0x10
    invoke-static {v1, p1}, LComparisonEdgesProtected;->mark(II)I
    move-result p1
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    sub-int/2addr p1, v2
    invoke-static {v4, v0}, LComparisonEdgesProtected;->mark(II)I
    move-result v0
    rsub-int/lit8 v0, v0, -0x1
    xor-int/2addr p0, v0
    invoke-static {v3, p0}, LComparisonEdgesProtected;->mark(II)I
    return p1
    :cond_0
    if-gt p1, p0, :cond_1
    const/16 v1, 0xe
    :try_start_1
    invoke-static {v1, v0}, LComparisonEdgesProtected;->mark(II)I
    move-result v0
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    goto :goto_1
    :cond_1
    if-eqz p0, :cond_2
    move v1, p1
    goto :goto_0
    :cond_2
    const/4 v1, 0x1
    :goto_0
    xor-int/2addr p1, v1
    :goto_1
    mul-int/lit8 v1, p0, 0x15
    mul-int/lit8 p1, p1, 0x2
    add-int/2addr v1, p1
    add-int/2addr v1, v0
    invoke-static {v4, v0}, LComparisonEdgesProtected;->mark(II)I
    move-result p1
    rsub-int/lit8 p1, p1, -0x1
    xor-int/2addr p0, p1
    invoke-static {v3, p0}, LComparisonEdgesProtected;->mark(II)I
    return v1
    :catchall_0
    move-exception p1
    invoke-static {v4, v0}, LComparisonEdgesProtected;->mark(II)I
    move-result v0
    rsub-int/lit8 v0, v0, -0x1
    xor-int/2addr p0, v0
    invoke-static {v3, p0}, LComparisonEdgesProtected;->mark(II)I
    throw p1
.end method

.method public static swapped(II)I
    .locals 5
    const/4 v0, 0x4
    const/16 v1, 0xb
    const/4 v2, 0x5
    const/4 v3, 0x0
    :try_start_0
    invoke-static {v0, p1}, LComparisonEdgesProtected;->mark(II)I
    move-result v0
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    sub-int v0, p0, v0
    if-gt v0, p1, :cond_3
    if-lt p0, v0, :cond_0
    goto :goto_3
    :cond_0
    if-le v0, p1, :cond_1
    if-lt p1, v0, :cond_1
    xor-int/lit8 v0, v0, 0x0
    goto :goto_1
    :cond_1
    const/4 v4, -0x1
    if-ge p0, v4, :cond_2
    move v4, p0
    goto :goto_0
    :cond_2
    move v4, p1
    :goto_0
    xor-int/2addr p0, v4
    :goto_1
    mul-int/lit8 p0, p0, 0x15
    mul-int/lit8 v4, p1, 0x2
    add-int/2addr p0, v4
    add-int/2addr p0, v0
    :goto_2
    invoke-static {v2, v3}, LComparisonEdgesProtected;->mark(II)I
    move-result v0
    sub-int/2addr p1, v0
    invoke-static {v1, p1}, LComparisonEdgesProtected;->mark(II)I
    return p0
    :cond_3
    :goto_3
    const/16 v0, 0xc
    :try_start_1
    invoke-static {v0, p0}, LComparisonEdgesProtected;->mark(II)I
    move-result p0
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    mul-int/2addr p0, v3
    goto :goto_2
    :catchall_0
    move-exception p0
    invoke-static {v2, v3}, LComparisonEdgesProtected;->mark(II)I
    move-result v0
    sub-int/2addr p1, v0
    invoke-static {v1, p1}, LComparisonEdgesProtected;->mark(II)I
    throw p0
.end method

.method public static handler(II)I
    .locals 3
    add-int/lit8 v0, p0, 0x2
    if-eqz v0, :cond_0
    const/4 v1, 0x3
    const/4 v2, 0x0
    :try_start_0
    invoke-static {v1, v2}, LComparisonEdgesProtected;->mark(II)I
    move-result v1
    add-int/2addr p0, v1
    goto :goto_0
    :cond_0
    const/16 v1, 0x8
    invoke-static {v1, p0}, LComparisonEdgesProtected;->mark(II)I
    move-result v0
    :goto_0
    const/16 v1, 0x9
    invoke-static {v1, v0}, LComparisonEdgesProtected;->mark(II)I
    move-result v1
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    xor-int/2addr v0, v1
    goto :goto_1
    :catch_0
    move-exception v1
    const/16 v1, 0xa
    invoke-static {v1, v0}, LComparisonEdgesProtected;->mark(II)I
    move-result v1
    const/16 v2, 0xb
    invoke-static {v2, p1}, LComparisonEdgesProtected;->mark(II)I
    move-result v2
    sub-int/2addr v1, v2
    add-int/2addr p1, v1
    :goto_1
    mul-int/lit8 p0, p0, 0x15
    mul-int/lit8 p1, p1, 0x2
    add-int/2addr p0, p1
    add-int/2addr p0, v0
    return p0
.end method

.method public static repeated(II)I
    .locals 3
    xor-int v0, p0, p1
    const/4 v1, -0x1
    if-eq v0, v1, :cond_1
    if-lt v0, p1, :cond_0
    move v0, p1
    goto :goto_0
    :cond_0
    const/16 v1, 0x8
    :try_start_0
    invoke-static {v1, p1}, LComparisonEdgesProtected;->mark(II)I
    move-result v0
    goto :goto_0
    :cond_1
    add-int/2addr p1, p1
    :goto_0
    const/16 v1, 0xc
    invoke-static {v1, p0}, LComparisonEdgesProtected;->mark(II)I
    move-result v1
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    xor-int/2addr v0, v1
    goto :goto_1
    :catch_0
    move-exception v1
    const/16 v1, 0xd
    const/4 v2, 0x3
    invoke-static {v1, v2}, LComparisonEdgesProtected;->mark(II)I
    move-result v1
    add-int/2addr p0, v1
    :goto_1
    xor-int/2addr p0, v0
    sub-int/2addr p0, p1
    return p0
.end method
