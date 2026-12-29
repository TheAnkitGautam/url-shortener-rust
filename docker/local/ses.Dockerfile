FROM node:24-alpine
RUN npm install -g aws-ses-v2-local@2.8.0
EXPOSE 8005
CMD ["aws-ses-v2-local", "--host=0.0.0.0"]
