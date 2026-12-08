      PROGRAM DBMMDR
C     Auto-generated bit-exact parity driver for DBMMOV (Rusty Etch).
      INTEGER CMN_ZZZZZZ(2048)
      COMMON /ZZZZZZ/ CMN_ZZZZZZ
      INTEGER A_INDEX1
      INTEGER A_INDEX2
      INTEGER A_NO
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  101 CONTINUE
      CMN_ZZZZZZ(1) = 2
      CMN_ZZZZZZ(2) = 3
      CMN_ZZZZZZ(3) = 4
      CMN_ZZZZZZ(4) = 1
      CMN_ZZZZZZ(5) = 2
      CMN_ZZZZZZ(6) = 3
      CMN_ZZZZZZ(7) = 4
      CMN_ZZZZZZ(8) = 1
      CMN_ZZZZZZ(9) = 2
      CMN_ZZZZZZ(10) = 3
      CMN_ZZZZZZ(11) = 4
      CMN_ZZZZZZ(12) = 1
      CMN_ZZZZZZ(13) = 2
      CMN_ZZZZZZ(14) = 3
      CMN_ZZZZZZ(15) = 4
      CMN_ZZZZZZ(16) = 1
      A_INDEX1 = 1
      A_INDEX2 = 2
      A_NO = 4
      CALL DBMMOV(A_INDEX1, A_INDEX2, A_NO)
      WRITE (6, 900) 1
      DO 102 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  102 CONTINUE
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  103 CONTINUE
      CMN_ZZZZZZ(1) = 1
      CMN_ZZZZZZ(2) = 2
      CMN_ZZZZZZ(3) = 3
      CMN_ZZZZZZ(4) = 4
      CMN_ZZZZZZ(5) = 1
      CMN_ZZZZZZ(6) = 2
      CMN_ZZZZZZ(7) = 3
      CMN_ZZZZZZ(8) = 4
      CMN_ZZZZZZ(9) = 1
      CMN_ZZZZZZ(10) = 2
      CMN_ZZZZZZ(11) = 3
      CMN_ZZZZZZ(12) = 4
      CMN_ZZZZZZ(13) = 1
      CMN_ZZZZZZ(14) = 2
      CMN_ZZZZZZ(15) = 3
      CMN_ZZZZZZ(16) = 4
      A_INDEX1 = 0
      A_INDEX2 = 0
      A_NO = 0
      CALL DBMMOV(A_INDEX1, A_INDEX2, A_NO)
      WRITE (6, 900) 2
      DO 104 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  105 CONTINUE
      CMN_ZZZZZZ(1) = 4
      CMN_ZZZZZZ(2) = 1
      CMN_ZZZZZZ(3) = 2
      CMN_ZZZZZZ(4) = 3
      CMN_ZZZZZZ(5) = 4
      CMN_ZZZZZZ(6) = 1
      CMN_ZZZZZZ(7) = 2
      CMN_ZZZZZZ(8) = 3
      CMN_ZZZZZZ(9) = 4
      CMN_ZZZZZZ(10) = 1
      CMN_ZZZZZZ(11) = 2
      CMN_ZZZZZZ(12) = 3
      CMN_ZZZZZZ(13) = 4
      CMN_ZZZZZZ(14) = 1
      CMN_ZZZZZZ(15) = 2
      CMN_ZZZZZZ(16) = 3
      A_INDEX1 = -3
      A_INDEX2 = -3
      A_NO = -3
      CALL DBMMOV(A_INDEX1, A_INDEX2, A_NO)
      WRITE (6, 900) 3
      DO 106 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  106 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
