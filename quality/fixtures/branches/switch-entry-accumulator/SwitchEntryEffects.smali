.class final LSwitchEntryEffects;
.super Ljava/lang/Object;

.field static trace:I
.field static throwAt:I
.field static failure:Ljava/lang/IllegalStateException;

.method public static mark(I)V
    .registers 2

    sget v0, LSwitchEntryEffects;->trace:I
    mul-int/lit8 v0, v0, 0xa
    add-int/2addr v0, p0
    sput v0, LSwitchEntryEffects;->trace:I
    sget v0, LSwitchEntryEffects;->throwAt:I
    if-ne p0, v0, :return
    sget-object v0, LSwitchEntryEffects;->failure:Ljava/lang/IllegalStateException;
    throw v0

    :return
    return-void
.end method
