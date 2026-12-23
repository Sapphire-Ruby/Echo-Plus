"""Create a new isolated test dataset for the ignored lifetime_flow UI test."""
import datetime as dt
from pathlib import Path
import os, re, sqlite3
root = Path(os.environ["ECHO_DATA_DIR"]).resolve()
root.mkdir(parents=True, exist_ok=False)
sql = (Path(__file__).resolve().parents[2] / 'echo-core/src/db.rs').read_text('utf-8')
c = sqlite3.connect(root / 'echo.db')
c.executescript("CREATE TABLE meta(key TEXT PRIMARY KEY,value TEXT); INSERT INTO meta VALUES('schema_version','2');")
for m in re.findall(r'r#"(.*?)"#',sql.split('const MIGRATIONS:')[1].split('];')[0],re.S):
    c.executescript(m)
first=dt.datetime.now().replace(hour=10,minute=0,second=0,microsecond=0)-dt.timedelta(days=151)
for idx,name in enumerate(['Studio','Studio','浏览器','音乐','笔记','文件管理器','不计入统计'],1):
    c.execute('insert into app(id,exe_path,exe_name,display_name,first_seen,excluded) values(?,?,?,?,?,?)',
              (idx,f'C:\\Demo{idx}\\{name}.exe',name+'.exe',name,int(first.timestamp()),int(idx==7)))
for i in range(20):
    t=int((first+dt.timedelta(days=i*7,minutes=(i%3)*30)).timestamp())
    c.execute('insert into focus_span values(?,?,?)',(1+i//10,t,t+5400))
    c.execute('insert into focus_span values(?,?,?)',(7,t+6000,t+16000))
for i in range(151):
    t=int((first+dt.timedelta(days=i,hours=5)).timestamp())
    c.execute('insert into focus_span values(?,?,?)',(3+i%4,t,t+600*(1+(i%7))))
c.commit()
c.close()
(root/'fixture-ok').touch()

